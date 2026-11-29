//! Interpretação do SPD lido pelo SMBus. Só funções puras.
//!
//! O Inspectre nunca escreve no SMBus, e isso limita o que dá para ler:
//! - DDR4 (EE1004): o EEPROM tem duas páginas de 256 bytes e a troca de
//!   página é uma escrita (SPA0/SPA1). Só a página atual é lida, e ela só é
//!   aceita se for a página 0 com CRC válido.
//! - DDR5 (SPD5118): o hub expõe 128 bytes do NVM por vez, e a página vem
//!   do registrador MR11, que mudaria por escrita. Só se lê a página que o
//!   hub já tem selecionada, e ela só é aceita se for a página 0.
//!
//! Fabricante, part number e os perfis XMP/EXPO ficam em páginas seguintes
//! nos dois padrões, então não aparecem sem uma escrita. Ver `SpdLimit`.

use serde::Serialize;
use ts_rs::TS;

/// Tipo de DRAM do byte 2 do SPD (JEDEC).
pub const SPD_TYPE_DDR4: u8 = 0x0C;
pub const SPD_TYPE_DDR5: u8 = 0x12;

/// Registradores do hub SPD5118 em endereçamento de 1 byte.
pub const SPD5118_MR0: u8 = 0x00;
pub const SPD5118_MR11: u8 = 0x0B;
pub const SPD5118_MR26: u8 = 0x1A;
pub const SPD5118_MR49: u8 = 0x31;
/// Em endereçamento de 1 byte, 0x80-0xFF lê o NVM da página selecionada.
pub const SPD5118_NVM_WINDOW: u8 = 0x80;

/// Timings JEDEC base gravados no SPD, já convertidos em ciclos.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct SpdTimings {
    /// Taxa de transferência máxima JEDEC (MT/s).
    pub speed_mts: u32,
    pub cl: u32,
    pub trcd: u32,
    pub trp: u32,
    pub tras: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SpdKind {
    Ddr4,
    Ddr5,
}

/// O que ficou de fora por exigir troca de página (escrita no SMBus).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SpdLimit {
    /// A página atual não é a 0; trocar exigiria escrita.
    PageNotZero,
    /// O hub está em endereçamento de 2 bytes; não lemos nesse modo.
    TwoByteAddressing,
    /// CRC da página 0 não confere (DDR4).
    BadCrc,
    /// O MR11 mudou durante a leitura (outro programa trocou a página):
    /// os bytes lidos podem misturar páginas e são descartados.
    PageChanged,
}

/// Resultado da leitura de um slot.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct SpdSlot {
    /// Endereço do SPD no SMBus (0x50-0x57): posição do slot no barramento,
    /// não identifica a máquina.
    pub smbus_address: u8,
    pub kind: SpdKind,
    /// Densidade de cada die em Gbit.
    pub die_density_gbit: Option<u32>,
    pub timings: Option<SpdTimings>,
    /// Temperatura do sensor do hub SPD5118 (só DDR5).
    pub temperature_c: Option<f32>,
    pub limit: Option<SpdLimit>,
}

/// Converte um tempo em ciclos com a tolerância de arredondamento da JEDEC
/// (0,3% para DDR5, 2,5% para DDR4 na prática dos guias de SPD).
fn to_clocks(time_ps: u32, tck_ps: u32, tolerance_permille: u32) -> u32 {
    if tck_ps == 0 {
        return 0;
    }
    let scaled = (time_ps as u64 * 1000) / tck_ps as u64;
    ((scaled + (1000 - tolerance_permille as u64)) / 1000) as u32
}

/// CRC-16 do SPD (polinômio 0x1021, valor inicial 0), JEDEC 21-C.
pub fn crc16(bytes: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &byte in bytes {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

/// Tempo DDR4 em ps: valor em MTB (125 ps) mais correção em FTB (1 ps, com
/// sinal).
fn ddr4_time(mtb: u32, ftb: u8) -> u32 {
    (mtb as i64 * 125 + (ftb as i8) as i64).max(0) as u32
}

/// Interpreta a página 0 (256 bytes) de um SPD DDR4.
pub fn parse_ddr4_page0(address: u8, page: &[u8]) -> SpdSlot {
    let mut slot = SpdSlot {
        smbus_address: address,
        kind: SpdKind::Ddr4,
        die_density_gbit: None,
        timings: None,
        temperature_c: None,
        limit: None,
    };
    if page.len() < 256 {
        slot.limit = Some(SpdLimit::BadCrc);
        return slot;
    }
    let stored = u16::from_le_bytes([page[126], page[127]]);
    if crc16(&page[..126]) != stored {
        slot.limit = Some(SpdLimit::BadCrc);
        return slot;
    }

    slot.die_density_gbit = match page[4] & 0x0F {
        // 0 = 256 Mb e 1 = 512 Mb ficam abaixo de 1 Gbit.
        2 => Some(1),
        3 => Some(2),
        4 => Some(4),
        5 => Some(8),
        6 => Some(16),
        7 => Some(32),
        _ => None,
    };

    let tck = ddr4_time(page[18] as u32, page[125]);
    let taa = ddr4_time(page[24] as u32, page[123]);
    let trcd = ddr4_time(page[25] as u32, page[122]);
    let trp = ddr4_time(page[26] as u32, page[121]);
    let tras = ddr4_time((((page[27] & 0x0F) as u32) << 8) | page[28] as u32, 0);

    if let Some(rate) = 2_000_000u32.checked_div(tck) {
        slot.timings = Some(SpdTimings {
            speed_mts: round_speed(rate),
            cl: to_clocks(taa, tck, 25),
            trcd: to_clocks(trcd, tck, 25),
            trp: to_clocks(trp, tck, 25),
            tras: to_clocks(tras, tck, 25),
        });
    }
    slot
}

/// Interpreta os primeiros 128 bytes (página 0) de um SPD DDR5.
pub fn parse_ddr5_page0(address: u8, page: &[u8]) -> SpdSlot {
    let mut slot = SpdSlot {
        smbus_address: address,
        kind: SpdKind::Ddr5,
        die_density_gbit: None,
        timings: None,
        temperature_c: None,
        limit: None,
    };
    if page.len() < 128 || page[2] != SPD_TYPE_DDR5 {
        return slot;
    }
    slot.die_density_gbit = match page[4] & 0x1F {
        1 => Some(4),
        2 => Some(8),
        3 => Some(12),
        4 => Some(16),
        5 => Some(24),
        6 => Some(32),
        7 => Some(48),
        8 => Some(64),
        _ => None,
    };
    let word = |i: usize| u16::from_le_bytes([page[i], page[i + 1]]) as u32;
    let tck = word(20);
    if let Some(rate) = 2_000_000u32.checked_div(tck) {
        slot.timings = Some(SpdTimings {
            speed_mts: round_speed(rate),
            cl: to_clocks(word(30), tck, 3),
            trcd: to_clocks(word(32), tck, 3),
            trp: to_clocks(word(34), tck, 3),
            tras: to_clocks(word(36), tck, 3),
        });
    }
    slot
}

/// Arredonda a taxa calculada para o múltiplo de 100 MT/s mais próximo
/// (2_000_000 / 416 ps dá 4807, que é DDR5-4800).
fn round_speed(mts: u32) -> u32 {
    ((mts + 50) / 100) * 100
}

/// Página selecionada no hub SPD5118, ou o motivo para não ler.
pub fn spd5118_page(mr11: u8) -> Result<u8, SpdLimit> {
    if mr11 & 0x08 != 0 {
        return Err(SpdLimit::TwoByteAddressing);
    }
    Ok(mr11 & 0x07)
}

/// Temperatura do sensor do SPD5118 (MR49/MR50): bits 12:2 em passos de
/// 0,25 °C, complemento de dois. `None` se o sensor estiver desligado
/// (MR26 bit 0).
pub fn spd5118_temperature(mr26: u8, mr49: u8, mr50: u8) -> Option<f32> {
    if mr26 & 0x01 != 0 {
        return None;
    }
    let raw = u16::from_le_bytes([mr49, mr50]);
    let mut value = ((raw >> 2) & 0x7FF) as i32;
    if value & 0x400 != 0 {
        value -= 0x800;
    }
    Some(value as f32 * 0.25)
}

/// O par MR0/MR1 de um SPD5118 vale 0x51, 0x18.
pub fn is_spd5118(mr0: u8, mr1: u8) -> bool {
    mr0 == 0x51 && mr1 == 0x18
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::crc16;

    /// Página 0 de um DDR4-3200 CL22 (22-22-22-52), dies de 8 Gbit.
    pub fn ddr4_3200_page0() -> Vec<u8> {
        let mut page = vec![0u8; 256];
        page[0] = 0x23;
        page[1] = 0x11;
        page[2] = super::SPD_TYPE_DDR4;
        page[3] = 0x02;
        page[4] = 0x45; // 8 Gbit, 2 bank groups
        page[17] = 0x00; // MTB 125 ps, FTB 1 ps
        page[18] = 0x05; // tCK = 5 * 125 = 625 ps
        page[125] = 0x00;
        page[24] = 0x6E; // tAA = 110 * 125 = 13750 ps
        page[123] = 0x00;
        page[25] = 0x6E;
        page[122] = 0x00;
        page[26] = 0x6E;
        page[121] = 0x00;
        // tRAS = 0x100 MTB = 32000 ps
        page[27] = 0x01;
        page[28] = 0x00;
        let crc = crc16(&page[..126]);
        page[126..128].copy_from_slice(&crc.to_le_bytes());
        page
    }

    /// Página 0 de um DDR5-4800 40-39-39-77 com dies de 16 Gbit.
    pub fn ddr5_4800_page0() -> Vec<u8> {
        let mut page = vec![0u8; 128];
        page[0] = 0x30;
        page[1] = 0x10;
        page[2] = super::SPD_TYPE_DDR5;
        page[3] = 0x02;
        page[4] = 0x04; // 16 Gbit
        let put = |page: &mut Vec<u8>, i: usize, v: u16| {
            page[i..i + 2].copy_from_slice(&v.to_le_bytes());
        };
        put(&mut page, 20, 416); // tCK
        put(&mut page, 30, 16_640); // tAA -> 40
        put(&mut page, 32, 16_000); // tRCD -> 39 (38,46 arredonda para 39)
        put(&mut page, 34, 16_000); // tRP
        put(&mut page, 36, 32_000); // tRAS -> 77
        page
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;

    #[test]
    fn crc16_confere_com_o_vetor_conhecido() {
        // CRC-16/XMODEM de "123456789" é 0x31C3.
        assert_eq!(crc16(b"123456789"), 0x31C3);
    }

    #[test]
    fn ddr4_pagina_0_vira_timings_jedec() {
        let slot = parse_ddr4_page0(0x50, &ddr4_3200_page0());
        assert_eq!(slot.limit, None);
        assert_eq!(slot.die_density_gbit, Some(8));
        assert_eq!(
            slot.timings,
            Some(SpdTimings {
                speed_mts: 3200,
                cl: 22,
                trcd: 22,
                trp: 22,
                tras: 52,
            })
        );
    }

    #[test]
    fn ddr4_com_crc_errado_nao_e_interpretado() {
        // Página 1 lida no lugar da 0, ou leitura corrompida.
        let mut page = ddr4_3200_page0();
        page[18] = 0x06;
        let slot = parse_ddr4_page0(0x51, &page);
        assert_eq!(slot.limit, Some(SpdLimit::BadCrc));
        assert_eq!(slot.timings, None);
    }

    #[test]
    fn ddr5_pagina_0_vira_timings_jedec() {
        let slot = parse_ddr5_page0(0x50, &ddr5_4800_page0());
        assert_eq!(slot.die_density_gbit, Some(16));
        assert_eq!(
            slot.timings,
            Some(SpdTimings {
                speed_mts: 4800,
                cl: 40,
                trcd: 39,
                trp: 39,
                tras: 77,
            })
        );
    }

    #[test]
    fn pagina_do_spd5118_vem_do_mr11() {
        assert_eq!(spd5118_page(0x00), Ok(0));
        assert_eq!(spd5118_page(0x05), Ok(5));
        assert_eq!(spd5118_page(0x08), Err(SpdLimit::TwoByteAddressing));
    }

    #[test]
    fn temperatura_do_spd5118_em_quartos_de_grau() {
        // 42,25 °C = 169 * 0,25 -> raw = 169 << 2
        let raw = (169u16 << 2).to_le_bytes();
        assert_eq!(spd5118_temperature(0, raw[0], raw[1]), Some(42.25));
        // -5 °C: 11 bits em complemento de dois
        let neg = ((0x800 - 20) << 2) as u16;
        let neg = neg.to_le_bytes();
        assert_eq!(spd5118_temperature(0, neg[0], neg[1]), Some(-5.0));
        assert_eq!(spd5118_temperature(1, raw[0], raw[1]), None);
    }

    #[test]
    fn identifica_o_hub_spd5118() {
        assert!(is_spd5118(0x51, 0x18));
        assert!(!is_spd5118(0x23, 0x11));
    }
}
