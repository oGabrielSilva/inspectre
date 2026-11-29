//! Implementação real do runtime sobre o `PawnIOLib.dll` instalado pelo
//! usuário. Nada aqui é instalado pelo Inspectre: o caminho vem do registro
//! gravado pelo instalador oficial do PawnIO.

use std::ffi::{c_void, CStr, CString};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, FreeLibrary, HANDLE, HMODULE, WAIT_ABANDONED, WAIT_OBJECT_0,
};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
};
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentThread, ReleaseMutex, SetThreadAffinityMask, WaitForSingleObject,
};
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY};
use winreg::RegKey;

use super::driver::{DriverError, Installation, ModuleId, PawnExecutor, PawnRuntime};

const UNINSTALL_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PawnIO";
const LIBRARY_NAME: &str = "PawnIOLib.dll";
/// HRESULT de `E_ACCESSDENIED` (processo sem elevação).
const E_ACCESSDENIED: i32 = 0x8007_0005_u32 as i32;

type Handle = *mut c_void;
type OpenFn = unsafe extern "system" fn(*mut Handle) -> i32;
type LoadFn = unsafe extern "system" fn(Handle, *const u8, usize) -> i32;
type ExecuteFn = unsafe extern "system" fn(
    Handle,
    *const i8,
    *const u64,
    usize,
    *mut u64,
    usize,
    *mut usize,
) -> i32;
type CloseFn = unsafe extern "system" fn(Handle) -> i32;
type RawFn = unsafe extern "system" fn() -> isize;
type VersionFn = unsafe extern "system" fn(*mut u32) -> i32;

/// Lê a instalação do PawnIO no registro. Não toca no driver.
pub fn detect_installation() -> Installation {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(key) = hklm.open_subkey_with_flags(UNINSTALL_KEY, KEY_READ | KEY_WOW64_64KEY) else {
        return Installation::NotInstalled;
    };
    let Ok(location) = key.get_value::<String, _>("InstallLocation") else {
        return Installation::NotInstalled;
    };
    let version = key.get_value::<String, _>("DisplayVersion").ok();
    let dir = PathBuf::from(location.trim().trim_matches('"'));
    let library = dir.join(LIBRARY_NAME);
    if !library.is_file() {
        return Installation::Broken {
            reason: format!("{} não encontrado", library.display()),
        };
    }
    Installation::Installed {
        version,
        location: dir.display().to_string(),
    }
}

/// Funções exportadas pelo `PawnIOLib.dll`. A DLL fica carregada enquanto
/// houver um `Library` vivo.
struct Library {
    module: HMODULE,
    open: OpenFn,
    load: LoadFn,
    execute: ExecuteFn,
    close: CloseFn,
}

// SAFETY: as funções do PawnIOLib são livres de estado global; o handle de
// cada executor é usado por um dono só (`&mut self`).
unsafe impl Send for Library {}
unsafe impl Sync for Library {}

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: `module` veio de LoadLibraryExW e nenhum executor vive mais
        // que o `Arc<Library>`.
        unsafe {
            let _ = FreeLibrary(self.module);
        }
    }
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

impl Library {
    fn load(dir: &Path) -> Result<Self, DriverError> {
        let path = dir.join(LIBRARY_NAME);
        let wide_path = wide(&path);
        // Só procura dependências na pasta da própria DLL e no System32, para
        // não carregar uma DLL plantada no diretório atual.
        // SAFETY: caminho terminado em zero, válido durante a chamada.
        let module = unsafe {
            LoadLibraryExW(
                PCWSTR(wide_path.as_ptr()),
                None,
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        }
        .map_err(|err| DriverError::LibraryLoad {
            message: format!("{}: {err}", path.display()),
        })?;

        let symbol = |name: &CStr| -> Result<RawFn, DriverError> {
            // SAFETY: nome terminado em zero; `module` é válido.
            unsafe { GetProcAddress(module, PCSTR(name.as_ptr().cast())) }.ok_or_else(|| {
                DriverError::LibraryLoad {
                    message: format!("símbolo {} ausente", name.to_string_lossy()),
                }
            })
        };

        let result = (|| {
            // SAFETY: as assinaturas seguem o PawnIOLib.h da versão 2.x.
            unsafe {
                Ok(Self {
                    module,
                    open: std::mem::transmute::<RawFn, OpenFn>(symbol(c"pawnio_open")?),
                    load: std::mem::transmute::<RawFn, LoadFn>(symbol(c"pawnio_load")?),
                    execute: std::mem::transmute::<RawFn, ExecuteFn>(symbol(c"pawnio_execute")?),
                    close: std::mem::transmute::<RawFn, CloseFn>(symbol(c"pawnio_close")?),
                })
            }
        })();
        if result.is_err() {
            // SAFETY: módulo recém-carregado, sem uso.
            unsafe {
                let _ = FreeLibrary(module);
            }
        }
        result
    }

    fn version(&self) -> Option<u32> {
        // SAFETY: nome terminado em zero; assinatura do PawnIOLib.h.
        let ptr = unsafe { GetProcAddress(self.module, PCSTR(c"pawnio_version".as_ptr().cast())) }?;
        let version_fn = unsafe { std::mem::transmute::<RawFn, VersionFn>(ptr) };
        let mut version = 0u32;
        // SAFETY: ponteiro válido para um u32.
        (unsafe { version_fn(&mut version) } >= 0).then_some(version)
    }
}

/// Runtime real: carrega a DLL uma vez e abre um executor por módulo.
pub struct WindowsRuntime {
    library: Arc<Library>,
}

impl WindowsRuntime {
    pub fn new(location: &str) -> Result<Self, DriverError> {
        let library = Library::load(Path::new(location))?;
        if let Some(v) = library.version() {
            tracing::info!(
                version = format!("{}.{}.{}", v >> 16, (v >> 8) & 0xFF, v & 0xFF),
                "PawnIOLib carregada"
            );
        }
        Ok(Self {
            library: Arc::new(library),
        })
    }
}

/// Mutex global com nome, o mesmo que LibreHardwareMonitor, OpenRGB e
/// outros usam para não disputar o barramento.
struct NamedMutex {
    handle: HANDLE,
}

/// Espera curta: se outro programa está usando o barramento, a leitura é
/// pulada em vez de travar a UI.
const MUTEX_TIMEOUT_MS: u32 = 100;

impl NamedMutex {
    fn acquire(name: &str) -> Result<Self, DriverError> {
        let wide_name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        // SAFETY: nome terminado em zero, válido durante a chamada.
        let handle =
            unsafe { CreateMutexW(None, false, PCWSTR(wide_name.as_ptr())) }.map_err(|err| {
                DriverError::Rejected {
                    reason: format!("mutex {name} indisponível: {err}"),
                }
            })?;
        // SAFETY: handle válido recém-criado.
        let wait = unsafe { WaitForSingleObject(handle, MUTEX_TIMEOUT_MS) };
        if wait == WAIT_OBJECT_0 || wait == WAIT_ABANDONED {
            Ok(Self { handle })
        } else {
            // SAFETY: handle válido, não adquirido.
            unsafe {
                let _ = CloseHandle(handle);
            }
            Err(DriverError::Rejected {
                reason: format!("{name} ocupado por outro programa"),
            })
        }
    }
}

impl Drop for NamedMutex {
    fn drop(&mut self) {
        // SAFETY: mutex adquirido por esta thread em `acquire`.
        unsafe {
            let _ = ReleaseMutex(self.handle);
            let _ = CloseHandle(self.handle);
        }
    }
}

/// Fixa a thread atual num núcleo enquanto viver. O `IntelMSR` e o
/// `AMDFamily17` leem o MSR do núcleo em que a thread está.
pub struct PinnedThread {
    previous: usize,
}

impl PinnedThread {
    pub fn to_cpu(cpu: u32) -> Option<Self> {
        // SAFETY: pseudo-handle da thread atual; máscara com um bit.
        let previous = unsafe { SetThreadAffinityMask(GetCurrentThread(), 1usize << cpu) };
        (previous != 0).then_some(Self { previous })
    }
}

impl Drop for PinnedThread {
    fn drop(&mut self) {
        // SAFETY: restaura a máscara devolvida por SetThreadAffinityMask.
        unsafe {
            SetThreadAffinityMask(GetCurrentThread(), self.previous);
        }
    }
}

impl PawnRuntime for WindowsRuntime {
    fn lock_smbus(&self) -> Result<Box<dyn std::any::Any>, DriverError> {
        Ok(Box::new(NamedMutex::acquire(
            r"Global\Access_SMBUS.HTP.Method",
        )?))
    }

    fn lock_pci(&self) -> Result<Box<dyn std::any::Any>, DriverError> {
        Ok(Box::new(NamedMutex::acquire(r"Global\Access_PCI")?))
    }

    fn open(&self, module: ModuleId, blob: &[u8]) -> Result<Box<dyn PawnExecutor>, DriverError> {
        let mut handle: Handle = std::ptr::null_mut();
        // SAFETY: ponteiro válido para receber o handle.
        let hr = unsafe { (self.library.open)(&mut handle) };
        if hr == E_ACCESSDENIED {
            return Err(DriverError::AccessDenied);
        }
        if hr < 0 || handle.is_null() {
            return Err(DriverError::Open { hresult: hr });
        }
        let executor = WindowsExecutor {
            library: self.library.clone(),
            handle,
        };
        // SAFETY: blob válido durante a chamada; handle recém-aberto.
        let hr = unsafe { (self.library.load)(handle, blob.as_ptr(), blob.len()) };
        if hr < 0 {
            // `executor` fecha o handle ao sair.
            return Err(DriverError::Load {
                module,
                hresult: hr,
            });
        }
        Ok(Box::new(executor))
    }
}

struct WindowsExecutor {
    library: Arc<Library>,
    handle: Handle,
}

// SAFETY: o handle é um HANDLE de arquivo do kernel, usado por um dono só.
unsafe impl Send for WindowsExecutor {}

impl Drop for WindowsExecutor {
    fn drop(&mut self) {
        // SAFETY: handle aberto por pawnio_open e ainda não fechado.
        unsafe {
            (self.library.close)(self.handle);
        }
    }
}

impl PawnExecutor for WindowsExecutor {
    fn execute(
        &mut self,
        function: &str,
        input: &[u64],
        out_len: usize,
    ) -> Result<Vec<u64>, DriverError> {
        let name = CString::new(function).map_err(|_| DriverError::Forbidden {
            function: function.to_string(),
        })?;
        let mut out = vec![0u64; out_len];
        let mut written = 0usize;
        // SAFETY: buffers válidos e dimensionados em número de u64, como pede
        // o PawnIOLib.h.
        let hr = unsafe {
            (self.library.execute)(
                self.handle,
                name.as_ptr(),
                input.as_ptr(),
                input.len(),
                out.as_mut_ptr(),
                out.len(),
                &mut written,
            )
        };
        if hr < 0 {
            return Err(DriverError::Execute {
                function: function.to_string(),
                hresult: hr,
            });
        }
        out.truncate(written.min(out_len));
        Ok(out)
    }
}
