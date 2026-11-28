//! Decodificação dos MSRs Intel lidos pelo módulo `IntelMSR`.
//!
//! Só funções puras: recebem o valor cru do MSR e devolvem a grandeza física.
//! A leitura em si fica em `sensors.rs`, atrás do guard de só leitura.

/// IA32_PERF_STATUS: bits 47:32 trazem a tensão do núcleo em 1/8192 V
/// (Sandy Bridge em diante).
pub const IA32_PERF_STATUS: u32 = 0x198;
/// MSR_TEMPERATURE_TARGET: TjMax nos bits 23:16.
pub const MSR_TEMPERATURE_TARGET: u32 = 0x1A2;
/// IA32_PACKAGE_THERM_STATUS: leitura digital do pacote.
pub const IA32_PACKAGE_THERM_STATUS: u32 = 0x1B1;
/// MSR_PLATFORM_INFO: razão máxima sem turbo nos bits 15:8.
pub const MSR_PLATFORM_INFO: u32 = 0xCE;

/// TjMax em °C. `None` quando o campo vem zerado (MSR não implementado).
pub fn tj_max(temperature_target: u64) -> Option<f32> {
    let value = ((temperature_target >> 16) & 0xFF) as f32;
    (value > 0.0).then_some(value)
}

/// Temperatura em °C a partir de IA32_THERM_STATUS (0x19C) ou
/// IA32_PACKAGE_THERM_STATUS. O bit 31 indica leitura válida.
pub fn temperature(therm_status: u64, tj_max: f32) -> Option<f32> {
    if therm_status & (1 << 31) == 0 {
        return None;
    }
    let delta = ((therm_status >> 16) & 0x7F) as f32;
    Some(tj_max - delta)
}

/// Tensão do núcleo em volts a partir de IA32_PERF_STATUS.
pub fn core_voltage(perf_status: u64) -> Option<f32> {
    let raw = (perf_status >> 32) & 0xFFFF;
    (raw != 0).then(|| raw as f32 / 8192.0)
}

/// Razão máxima sem turbo (multiplicador base) de MSR_PLATFORM_INFO.
pub fn max_non_turbo_ratio(platform_info: u64) -> Option<u32> {
    let ratio = ((platform_info >> 8) & 0xFF) as u32;
    (ratio != 0).then_some(ratio)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tj_max_vem_dos_bits_23_a_16() {
        assert_eq!(tj_max(0x0064_0000), Some(100.0));
        assert_eq!(tj_max(0x0F69_0A00), Some(105.0));
        assert_eq!(tj_max(0), None);
    }

    #[test]
    fn temperatura_e_tjmax_menos_a_leitura_digital() {
        // bit 31 ligado, leitura digital 0x23 = 35 abaixo do TjMax.
        let status = (1u64 << 31) | (0x23 << 16);
        assert_eq!(temperature(status, 100.0), Some(65.0));
    }

    #[test]
    fn temperatura_sem_bit_de_validade_e_ignorada() {
        assert_eq!(temperature(0x23 << 16, 100.0), None);
    }

    #[test]
    fn tensao_em_1_8192_volt() {
        // 0x2333 / 8192 = 1.1000 V
        let status = 0x2333u64 << 32;
        let v = core_voltage(status).unwrap();
        assert!((v - 1.1000).abs() < 0.0005, "{v}");
        assert_eq!(core_voltage(0x0000_0000_1F00), None);
    }

    #[test]
    fn razao_base_vem_dos_bits_15_a_8() {
        assert_eq!(max_non_turbo_ratio(0x0800_83F1_2400), Some(0x24));
        assert_eq!(max_non_turbo_ratio(0), None);
    }
}
