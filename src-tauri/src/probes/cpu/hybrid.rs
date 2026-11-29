//! Núcleos híbridos (P/E) pela leaf 0x1A do CPUID.
//!
//! A leaf 0x1A descreve só o processador lógico que executa a instrução. Para
//! montar o mapa inteiro, uma thread curta é fixada em cada processador lógico
//! (`SetThreadAffinityMask`, sem admin) e lê a leaf ali.

// Só o Windows lê a leaf 0x1A por enquanto; no Linux, a leitura P/E ainda falta.
#![cfg_attr(not(windows), allow(dead_code))]

use super::types::{CoreKind, HybridInfo};

/// Lê o tipo de cada processador lógico. Só roda em CPUs que se declaram
/// híbridas (leaf 7, EDX bit 15) e com até 64 processadores lógicos, o limite
/// de uma máscara de afinidade num único grupo do Windows.
#[cfg(windows)]
pub fn read(threads: u16, physical_cores: u16) -> Option<HybridInfo> {
    use windows::Win32::System::Threading::{GetCurrentThread, SetThreadAffinityMask};

    if !declares_hybrid() || threads == 0 || u32::from(threads) > usize::BITS {
        return None;
    }
    let kinds: Vec<Option<CoreKind>> = (0..threads)
        .map(|cpu| {
            std::thread::spawn(move || {
                // Se o processador atual não estiver na máscara, o Windows
                // reagenda a thread antes de a chamada retornar.
                let previous = unsafe { SetThreadAffinityMask(GetCurrentThread(), 1usize << cpu) };
                if previous == 0 {
                    return None;
                }
                core_kind_from_leaf_1a(raw_cpuid::cpuid!(0x1A, 0).eax)
            })
            .join()
            .ok()
            .flatten()
        })
        .collect();
    summarize(&kinds, physical_cores)
}

#[cfg(not(windows))]
pub fn read(_threads: u16, _physical_cores: u16) -> Option<HybridInfo> {
    None
}

#[cfg(windows)]
fn declares_hybrid() -> bool {
    const HYBRID_BIT: u32 = 1 << 15;
    raw_cpuid::cpuid!(0).eax >= 0x1A && raw_cpuid::cpuid!(7, 0).edx & HYBRID_BIT != 0
}

/// Tipo de núcleo em EAX[31:24] da leaf 0x1A (Intel SDM, vol. 2A).
pub fn core_kind_from_leaf_1a(eax: u32) -> Option<CoreKind> {
    match eax >> 24 {
        0x40 => Some(CoreKind::Performance),
        0x20 => Some(CoreKind::Efficient),
        _ => None,
    }
}

/// Resume o mapa por processador lógico. Núcleos E não têm SMT nas gerações
/// híbridas da Intel, então cada thread E é um núcleo físico E e o restante
/// dos núcleos físicos são P.
pub fn summarize(kinds: &[Option<CoreKind>], physical_cores: u16) -> Option<HybridInfo> {
    let kinds_per_thread: Vec<CoreKind> = kinds.iter().copied().collect::<Option<_>>()?;
    let count = |kind| kinds_per_thread.iter().filter(|k| **k == kind).count() as u16;
    let performance_threads = count(CoreKind::Performance);
    let efficient_threads = count(CoreKind::Efficient);
    if performance_threads == 0 || efficient_threads == 0 || efficient_threads >= physical_cores {
        return None;
    }
    Some(HybridInfo {
        performance_cores: physical_cores - efficient_threads,
        efficient_cores: efficient_threads,
        performance_threads,
        efficient_threads,
        kinds_per_thread,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tipo_de_nucleo_pelo_eax() {
        assert_eq!(
            core_kind_from_leaf_1a(0x4000_0001),
            Some(CoreKind::Performance)
        );
        assert_eq!(
            core_kind_from_leaf_1a(0x2000_0001),
            Some(CoreKind::Efficient)
        );
        assert_eq!(core_kind_from_leaf_1a(0), None);
        assert_eq!(core_kind_from_leaf_1a(0x1000_0000), None);
    }

    #[test]
    fn raptor_lake_6p_8e() {
        // i5-13600K: 6 P com HT (12 threads) + 8 E = 20 threads, 14 núcleos.
        let mut kinds = vec![Some(CoreKind::Performance); 12];
        kinds.extend(vec![Some(CoreKind::Efficient); 8]);
        let info = summarize(&kinds, 14).unwrap();
        assert_eq!(info.performance_cores, 6);
        assert_eq!(info.efficient_cores, 8);
        assert_eq!(info.performance_threads, 12);
        assert_eq!(info.efficient_threads, 8);
        assert_eq!(info.kinds_per_thread.len(), 20);
    }

    #[test]
    fn cpu_sem_nucleo_e_nao_e_hibrida() {
        let kinds = vec![Some(CoreKind::Performance); 16];
        assert!(summarize(&kinds, 8).is_none());
        assert!(summarize(&[None, None], 2).is_none());
        assert!(summarize(&[], 0).is_none());
    }

    #[test]
    fn leitura_real_nao_quebra_em_cpu_nao_hibrida() {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get() as u16);
        if let Some(info) = read(threads, threads) {
            assert_eq!(info.kinds_per_thread.len(), threads as usize);
        }
    }

    #[test]
    fn leitura_incompleta_nao_inventa_contagem() {
        let kinds = vec![Some(CoreKind::Performance), None, Some(CoreKind::Efficient)];
        assert!(summarize(&kinds, 3).is_none());
    }
}
