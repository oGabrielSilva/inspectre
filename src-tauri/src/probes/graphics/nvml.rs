//! GPU NVIDIA pela NVML, a biblioteca que vem com o driver NVIDIA.
//!
//! A DLL é carregada só se existir (`nvml.dll` no System32 nos drivers
//! atuais, ou na pasta NVSMI nos antigos). Sem NVIDIA, sem driver ou com uma
//! função ausente, o campo fica `None` e nada mais muda.

use std::ffi::c_void;

use super::types::NvidiaDetails;

/// Uma GPU como a NVML vê, com o endereço PCI para casar com o DXGI.
#[derive(Debug, Clone, PartialEq)]
pub struct NvidiaGpu {
    pub pci_bus: u32,
    pub vendor_id: u32,
    pub device_id: u32,
    pub subsys_id: u32,
    pub details: NvidiaDetails,
}

/// `nvmlPciInfo_t.pciDeviceId`: device nos 16 bits altos, vendor nos baixos.
pub fn split_pci_device_id(pci_device_id: u32) -> (u32, u32) {
    (pci_device_id & 0xFFFF, pci_device_id >> 16)
}

/// Texto C de tamanho fixo (até o primeiro NUL), vazio vira `None`.
pub fn c_string(buffer: &[u8]) -> Option<String> {
    let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    let text = String::from_utf8_lossy(&buffer[..end]).trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Casa um adapter DXGI com uma GPU da NVML: pelo barramento PCI quando ele
/// é conhecido, senão pelos IDs. Cada GPU é usada uma vez.
pub fn match_gpu(
    gpus: &[NvidiaGpu],
    used: &mut [bool],
    ids: (u32, u32, u32),
    pci_bus: Option<u32>,
) -> Option<usize> {
    let (vendor_id, device_id, subsys_id) = ids;
    let same_ids = |g: &NvidiaGpu| {
        g.vendor_id == vendor_id
            && g.device_id == device_id
            && (subsys_id == 0 || g.subsys_id == subsys_id)
    };
    let free = |i: usize| !used[i];
    let index = match pci_bus {
        Some(bus) => gpus
            .iter()
            .enumerate()
            .position(|(i, g)| free(i) && same_ids(g) && g.pci_bus == bus),
        None => gpus
            .iter()
            .enumerate()
            .position(|(i, g)| free(i) && same_ids(g)),
    }?;
    used[index] = true;
    Some(index)
}

/// Todas as GPUs NVIDIA visíveis. Vazio quando a NVML não existe.
#[cfg(windows)]
pub fn read_all() -> Vec<NvidiaGpu> {
    shared().map(Nvml::read_all).unwrap_or_default()
}

/// NVML carregada e inicializada uma única vez por processo. `nvmlInit`
/// acorda a GPU dedicada em notebooks Optimus, então cada snapshot reaproveita
/// a mesma instância; o sistema libera a DLL quando o processo termina.
#[cfg(windows)]
fn shared() -> Option<&'static Nvml> {
    static NVML: std::sync::OnceLock<Option<Nvml>> = std::sync::OnceLock::new();
    NVML.get_or_init(Nvml::load).as_ref()
}

#[cfg(not(windows))]
pub fn read_all() -> Vec<NvidiaGpu> {
    Vec::new()
}

type Device = *mut c_void;
type Return = i32;
const NVML_SUCCESS: Return = 0;

const CLOCK_GRAPHICS: u32 = 0;
const CLOCK_MEM: u32 = 2;
const TEMPERATURE_GPU: u32 = 0;
const VBIOS_BUFFER: usize = 32;

#[repr(C)]
#[derive(Default)]
struct PciInfo {
    bus_id_legacy: [u8; 16],
    domain: u32,
    bus: u32,
    device: u32,
    pci_device_id: u32,
    pci_sub_system_id: u32,
    bus_id: [u8; 32],
}

#[repr(C)]
#[derive(Default)]
struct Utilization {
    gpu: u32,
    memory: u32,
}

#[repr(C)]
#[derive(Default)]
struct Memory {
    total: u64,
    free: u64,
    used: u64,
}

/// NVML carregada e inicializada. `nvmlShutdown` roda no `Drop`, antes de a
/// DLL ser descarregada (os campos caem na ordem em que foram declarados).
#[cfg(windows)]
struct Nvml {
    shutdown: unsafe extern "C" fn() -> Return,
    library: libloading::Library,
}

#[cfg(windows)]
impl Nvml {
    fn load() -> Option<Self> {
        // Só System32: uma nvml.dll plantada na pasta do app não é carregada.
        const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0000_0800;
        let system = unsafe {
            libloading::os::windows::Library::load_with_flags(
                "nvml.dll",
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        };
        match system {
            Ok(library) => Self::init(library.into()),
            Err(_) => {
                let program_files = std::env::var_os("ProgramW6432")
                    .or_else(|| std::env::var_os("ProgramFiles"))?;
                let legacy =
                    std::path::Path::new(&program_files).join(r"NVIDIA Corporation\NVSMI\nvml.dll");
                Self::load_from(&legacy)
            }
        }
    }

    /// Caminho absoluto; a DLL ausente vira `None`.
    fn load_from(path: impl AsRef<std::ffi::OsStr>) -> Option<Self> {
        const LOAD_WITH_ALTERED_SEARCH_PATH: u32 = 0x0000_0008;
        let library = unsafe {
            libloading::os::windows::Library::load_with_flags(path, LOAD_WITH_ALTERED_SEARCH_PATH)
        }
        .ok()?;
        Self::init(library.into())
    }

    fn init(library: libloading::Library) -> Option<Self> {
        let init: unsafe extern "C" fn() -> Return =
            *unsafe { library.get(b"nvmlInit_v2\0") }.ok()?;
        let shutdown: unsafe extern "C" fn() -> Return =
            *unsafe { library.get(b"nvmlShutdown\0") }.ok()?;
        let status = unsafe { init() };
        if status != NVML_SUCCESS {
            tracing::debug!(status, "nvmlInit_v2 falhou");
            return None;
        }
        Some(Self { shutdown, library })
    }

    fn symbol<T: Copy>(&self, name: &[u8]) -> Option<T> {
        unsafe { self.library.get::<T>(name) }.ok().map(|s| *s)
    }

    fn read_all(&self) -> Vec<NvidiaGpu> {
        type Count = unsafe extern "C" fn(*mut u32) -> Return;
        type ByIndex = unsafe extern "C" fn(u32, *mut Device) -> Return;

        let (Some(count_fn), Some(by_index)) = (
            self.symbol::<Count>(b"nvmlDeviceGetCount_v2\0"),
            self.symbol::<ByIndex>(b"nvmlDeviceGetHandleByIndex_v2\0"),
        ) else {
            return Vec::new();
        };
        let mut count = 0u32;
        if unsafe { count_fn(&mut count) } != NVML_SUCCESS {
            return Vec::new();
        }
        (0..count)
            .filter_map(|index| {
                let mut device: Device = std::ptr::null_mut();
                (unsafe { by_index(index, &mut device) } == NVML_SUCCESS)
                    .then(|| self.read_device(device))
                    .flatten()
            })
            .collect()
    }

    fn read_device(&self, device: Device) -> Option<NvidiaGpu> {
        type GetPci = unsafe extern "C" fn(Device, *mut PciInfo) -> Return;
        let get_pci = self
            .symbol::<GetPci>(b"nvmlDeviceGetPciInfo_v3\0")
            .or_else(|| self.symbol::<GetPci>(b"nvmlDeviceGetPciInfo_v2\0"))?;
        let mut pci = PciInfo::default();
        if unsafe { get_pci(device, &mut pci) } != NVML_SUCCESS {
            return None;
        }
        let (vendor_id, device_id) = split_pci_device_id(pci.pci_device_id);

        let utilization = self.out::<Utilization>(device, b"nvmlDeviceGetUtilizationRates\0");
        let memory = self.out::<Memory>(device, b"nvmlDeviceGetMemoryInfo\0");
        let details = NvidiaDetails {
            gpu_clock_mhz: self.clock(device, b"nvmlDeviceGetClockInfo\0", CLOCK_GRAPHICS),
            memory_clock_mhz: self.clock(device, b"nvmlDeviceGetClockInfo\0", CLOCK_MEM),
            max_gpu_clock_mhz: self.clock(device, b"nvmlDeviceGetMaxClockInfo\0", CLOCK_GRAPHICS),
            max_memory_clock_mhz: self.clock(device, b"nvmlDeviceGetMaxClockInfo\0", CLOCK_MEM),
            temperature_c: self.clock(device, b"nvmlDeviceGetTemperature\0", TEMPERATURE_GPU),
            gpu_utilization_pct: utilization.as_ref().map(|u| u.gpu),
            memory_utilization_pct: utilization.as_ref().map(|u| u.memory),
            power_w: self
                .out::<u32>(device, b"nvmlDeviceGetPowerUsage\0")
                .map(|mw| mw as f32 / 1000.0),
            memory_total_bytes: memory.as_ref().map(|m| m.total),
            memory_used_bytes: memory.as_ref().map(|m| m.used),
            vbios_version: self.vbios(device),
            // Só nos drivers R520+; ausente nos antigos.
            cuda_cores: self.out::<u32>(device, b"nvmlDeviceGetNumGpuCores\0"),
        };
        Some(NvidiaGpu {
            pci_bus: pci.bus,
            vendor_id,
            device_id,
            subsys_id: pci.pci_sub_system_id,
            details,
        })
    }

    /// Funções `(device, *mut T)`.
    fn out<T: Default>(&self, device: Device, name: &[u8]) -> Option<T> {
        let call = self.symbol::<unsafe extern "C" fn(Device, *mut T) -> Return>(name)?;
        let mut value = T::default();
        (unsafe { call(device, &mut value) } == NVML_SUCCESS).then_some(value)
    }

    /// Funções `(device, tipo, *mut u32)`: clocks e temperatura.
    fn clock(&self, device: Device, name: &[u8], kind: u32) -> Option<u32> {
        let call = self.symbol::<unsafe extern "C" fn(Device, u32, *mut u32) -> Return>(name)?;
        let mut value = 0u32;
        (unsafe { call(device, kind, &mut value) } == NVML_SUCCESS).then_some(value)
    }

    fn vbios(&self, device: Device) -> Option<String> {
        type GetVbios = unsafe extern "C" fn(Device, *mut u8, u32) -> Return;
        let call = self.symbol::<GetVbios>(b"nvmlDeviceGetVbiosVersion\0")?;
        let mut buffer = [0u8; VBIOS_BUFFER];
        let status = unsafe { call(device, buffer.as_mut_ptr(), VBIOS_BUFFER as u32) };
        (status == NVML_SUCCESS)
            .then(|| c_string(&buffer))
            .flatten()
    }
}

#[cfg(windows)]
impl Drop for Nvml {
    fn drop(&mut self) {
        unsafe {
            (self.shutdown)();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu(bus: u32, subsys: u32) -> NvidiaGpu {
        NvidiaGpu {
            pci_bus: bus,
            vendor_id: 0x10de,
            device_id: 0x2504,
            subsys_id: subsys,
            details: NvidiaDetails::default(),
        }
    }

    #[test]
    fn id_pci_da_nvml() {
        assert_eq!(split_pci_device_id(0x2504_10de), (0x10de, 0x2504));
        assert_eq!(split_pci_device_id(0), (0, 0));
    }

    #[test]
    fn string_c_ate_o_nul() {
        assert_eq!(
            c_string(b"96.00.6B.00.01\0lixo").as_deref(),
            Some("96.00.6B.00.01")
        );
        assert_eq!(c_string(b"sem nul").as_deref(), Some("sem nul"));
        assert_eq!(c_string(b"\0\0\0"), None);
        assert_eq!(c_string(b"  \0"), None);
    }

    #[test]
    fn casa_pelo_barramento_antes_dos_ids() {
        let gpus = [gpu(1, 0x1234_1462), gpu(2, 0x1234_1462)];
        let mut used = vec![false; 2];
        let ids = (0x10de, 0x2504, 0x1234_1462);
        assert_eq!(match_gpu(&gpus, &mut used, ids, Some(2)), Some(1));
        assert_eq!(match_gpu(&gpus, &mut used, ids, Some(1)), Some(0));
        assert_eq!(match_gpu(&gpus, &mut used, ids, Some(1)), None);
    }

    #[test]
    fn sem_barramento_casa_pelos_ids_uma_vez_cada() {
        let gpus = [gpu(1, 0x1234_1462), gpu(2, 0x1234_1462)];
        let mut used = vec![false; 2];
        let ids = (0x10de, 0x2504, 0x1234_1462);
        assert_eq!(match_gpu(&gpus, &mut used, ids, None), Some(0));
        assert_eq!(match_gpu(&gpus, &mut used, ids, None), Some(1));
        assert_eq!(match_gpu(&gpus, &mut used, ids, None), None);
        let mut fresh = vec![false; 2];
        assert_eq!(
            match_gpu(&gpus, &mut fresh, (0x1002, 0x15bf, 0), None),
            None,
            "AMD não casa com NVIDIA"
        );
    }

    #[test]
    fn sem_nvidia_nada_quebra() {
        // Nesta máquina pode não haver NVIDIA; com ou sem, não pode entrar em
        // panic e cada GPU devolvida precisa ser NVIDIA.
        for gpu in read_all() {
            assert_eq!(gpu.vendor_id, 0x10de);
        }
    }

    #[cfg(windows)]
    #[test]
    fn dll_inexistente_vira_none() {
        assert!(Nvml::load_from(r"C:\nao\existe\nvml.dll").is_none());
    }

    #[cfg(windows)]
    #[test]
    fn nvml_e_carregada_uma_vez_e_reaproveitada() {
        // nvmlInit acorda a GPU dedicada em notebooks Optimus: só uma vez por
        // processo, nunca a cada snapshot.
        let first = shared().map(|n| n as *const Nvml);
        let second = shared().map(|n| n as *const Nvml);
        assert_eq!(first, second);
    }
}
