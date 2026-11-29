//! BCLK a partir da frequência medida do TSC.
//!
//! O TSC conta em frequência fixa: no Intel, razão base x BCLK; no AMD Zen,
//! a frequência do P-state 0. Medindo o TSC contra o relógio do sistema e
//! dividindo pelo multiplicador lido do MSR, sobra o BCLK real.

use std::time::{Duration, Instant};

/// BCLK no Intel: TSC medido / razão máxima sem turbo.
pub fn intel_bclk(tsc_mhz: f64, base_ratio: u32) -> Option<f64> {
    (base_ratio > 0 && tsc_mhz > 0.0).then(|| tsc_mhz / base_ratio as f64)
}

/// BCLK no AMD: o P-state 0 é calculado supondo referência de 100 MHz, então
/// o BCLK real é 100 x (TSC medido / P0 nominal).
pub fn amd_bclk(tsc_mhz: f64, p0_nominal_mhz: f64) -> Option<f64> {
    (p0_nominal_mhz > 0.0 && tsc_mhz > 0.0).then(|| 100.0 * tsc_mhz / p0_nominal_mhz)
}

/// Mede a frequência do TSC em MHz contra `Instant` durante `window`.
/// `rdtsc` roda em user-mode, não precisa do driver.
#[cfg(target_arch = "x86_64")]
pub fn measure_tsc_mhz(window: Duration) -> f64 {
    // SAFETY: `_rdtsc` só lê o contador de timestamp; existe em todo x86_64.
    let read = || unsafe { core::arch::x86_64::_rdtsc() };
    let start_time = Instant::now();
    let start_tsc = read();
    std::thread::sleep(window);
    let end_tsc = read();
    let elapsed = start_time.elapsed().as_secs_f64();
    if elapsed <= 0.0 {
        return 0.0;
    }
    (end_tsc.wrapping_sub(start_tsc)) as f64 / elapsed / 1_000_000.0
}

#[cfg(not(target_arch = "x86_64"))]
pub fn measure_tsc_mhz(_window: Duration) -> f64 {
    let _ = Instant::now();
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intel_divide_o_tsc_pela_razao_base() {
        let bclk = intel_bclk(3600.6, 36).unwrap();
        assert!((bclk - 100.0167).abs() < 0.001, "{bclk}");
        assert_eq!(intel_bclk(3600.0, 0), None);
    }

    #[test]
    fn amd_escala_os_100_mhz_pelo_p0() {
        let bclk = amd_bclk(4203.0, 4200.0).unwrap();
        assert!((bclk - 100.0714).abs() < 0.001, "{bclk}");
        assert_eq!(amd_bclk(4200.0, 0.0), None);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn tsc_medido_e_plausivel() {
        let mhz = measure_tsc_mhz(Duration::from_millis(50));
        assert!(mhz > 100.0 && mhz < 10_000.0, "{mhz}");
    }
}
