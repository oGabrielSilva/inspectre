//! Decodificação do SPD (Serial Presence Detect) de DDR4 e DDR5.
//!
//! Só os campos que a aba Memória mostra: tipo, form factor, capacidade,
//! velocidade JEDEC, fabricante (código JEDEC JEP106), part number, serial e
//! largura. Perfis XMP/EXPO ficam para o modo avançado.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

#[derive(Debug, Clone, PartialEq)]
pub struct SpdModule {
    pub memory_type: &'static str,
    pub form_factor: Option<&'static str>,
    pub size_bytes: u64,
    pub speed_mts: Option<u32>,
    pub manufacturer: Option<String>,
    pub part_number: Option<String>,
    pub serial: Option<String>,
    pub data_width: Option<u16>,
    pub total_width: Option<u16>,
    pub voltage_v: Option<f32>,
}

/// Byte 2 do SPD: tipo de memória.
const DDR4: u8 = 0x0C;
const DDR5: u8 = 0x12;

pub fn parse_spd(bytes: &[u8]) -> Option<SpdModule> {
    match *bytes.get(2)? {
        DDR4 if bytes.len() >= 512 => Some(parse_ddr4(bytes)),
        DDR5 if bytes.len() >= 1024 => Some(parse_ddr5(bytes)),
        _ => None,
    }
}

/// JEDEC 21-C 4.1.2.L-6 (DDR4 SPD).
fn parse_ddr4(spd: &[u8]) -> SpdModule {
    // Byte 4, bits 3:0: capacidade de cada die em Mb.
    let die_mbit: u64 = match spd[4] & 0x0F {
        0 => 256,
        1 => 512,
        2 => 1024,
        3 => 2048,
        4 => 4096,
        5 => 8192,
        6 => 16384,
        7 => 32768,
        8 => 12288,
        9 => 24576,
        _ => 0,
    };
    let device_width: u64 = 4 << (spd[12] & 0x07).min(3);
    let ranks = u64::from((spd[12] >> 3) & 0x07) + 1;
    let bus_width: u64 = 8 << (spd[13] & 0x07).min(3);
    let ecc_bits: u16 = if (spd[13] >> 3) & 0x03 == 1 { 8 } else { 0 };
    // Byte 6: pacote 3DS (sinal 0b10) empilha vários dies por rank lógico.
    let dies = if spd[6] & 0x03 == 0x02 {
        u64::from((spd[6] >> 4) & 0x07) + 1
    } else {
        1
    };
    let size_bytes = die_mbit * 1024 * 1024 / 8 * (bus_width / device_width) * ranks * dies;

    // tCKAVGmin: byte 18 em MTB (125 ps) mais o ajuste fino com sinal do byte 125 (1 ps).
    let tck_ps = i64::from(spd[18]) * 125 + i64::from(spd[125] as i8);

    SpdModule {
        memory_type: "DDR4",
        form_factor: module_form_factor(spd[3] & 0x0F),
        size_bytes,
        speed_mts: data_rate(tck_ps),
        manufacturer: jedec_manufacturer(spd[320], spd[321]),
        part_number: ascii_field(&spd[329..349]),
        serial: serial(&spd[325..329]),
        data_width: Some(bus_width as u16),
        total_width: Some(bus_width as u16 + ecc_bits),
        voltage_v: (spd[11] & 0x01 == 1).then_some(1.2),
    }
}

/// JEDEC JESD400-5 (DDR5 SPD).
fn parse_ddr5(spd: &[u8]) -> SpdModule {
    // Byte 4: bits 4:0 densidade do die em Gb, bits 7:5 dies por pacote.
    let die_gbit: u64 = match spd[4] & 0x1F {
        1 => 4,
        2 => 8,
        3 => 12,
        4 => 16,
        5 => 24,
        6 => 32,
        7 => 48,
        8 => 64,
        _ => 0,
    };
    let dies: u64 = match spd[4] >> 5 {
        0 => 1,
        2 => 2,
        3 => 4,
        4 => 8,
        5 => 16,
        _ => 1,
    };
    let device_width: u64 = 4 << ((spd[6] >> 5) & 0x07).min(3);
    let ranks = u64::from((spd[234] >> 3) & 0x07) + 1;
    let channel_width: u64 = 8 << (spd[235] & 0x07).min(3);
    let subchannels = u64::from((spd[235] >> 5) & 0x03) + 1;
    let ecc_bits: u64 = match (spd[235] >> 3) & 0x03 {
        1 => 4,
        2 => 8,
        _ => 0,
    };
    let size_bytes = subchannels
        * (channel_width / device_width)
        * dies
        * (die_gbit * 1024 * 1024 * 1024 / 8)
        * ranks;

    // tCKAVGmin em ps, little-endian nos bytes 20 e 21.
    let tck_ps = i64::from(u16::from_le_bytes([spd[20], spd[21]]));
    let data_width = (channel_width * subchannels) as u16;

    SpdModule {
        memory_type: "DDR5",
        form_factor: module_form_factor(spd[3] & 0x0F),
        size_bytes,
        speed_mts: data_rate(tck_ps),
        manufacturer: jedec_manufacturer(spd[512], spd[513]),
        part_number: ascii_field(&spd[521..551]),
        serial: serial(&spd[517..521]),
        data_width: Some(data_width),
        total_width: Some(data_width + (ecc_bits * subchannels) as u16),
        voltage_v: Some(1.1),
    }
}

/// Byte 3, bits 3:0 (mesma tabela em DDR4 e DDR5 para os tipos comuns).
fn module_form_factor(code: u8) -> Option<&'static str> {
    match code {
        0x01 => Some("RDIMM"),
        0x02 => Some("DIMM"),
        0x03 => Some("SODIMM"),
        0x04 => Some("LRDIMM"),
        _ => None,
    }
}

/// Taxa de dados em MT/s a partir do tCK. Arredonda para a velocidade JEDEC
/// mais próxima (938 ps dá 2132,2 e o módulo é vendido como 2133).
fn data_rate(tck_ps: i64) -> Option<u32> {
    const JEDEC_RATES: [u32; 22] = [
        1600, 1866, 2133, 2400, 2666, 2933, 3200, 3600, 4000, 4400, 4800, 5200, 5600, 6000, 6400,
        6800, 7200, 7600, 8000, 8400, 8800, 9200,
    ];
    if tck_ps <= 0 {
        return None;
    }
    let rate = 2_000_000.0 / tck_ps as f64;
    let nearest = JEDEC_RATES.iter().copied().min_by(|a, b| {
        let da = (f64::from(*a) - rate).abs();
        let db = (f64::from(*b) - rate).abs();
        da.total_cmp(&db)
    })?;
    if (f64::from(nearest) - rate).abs() / rate < 0.01 {
        Some(nearest)
    } else {
        Some(rate.round() as u32)
    }
}

fn ascii_field(bytes: &[u8]) -> Option<String> {
    let text: String = bytes
        .iter()
        .filter(|b| b.is_ascii_graphic() || **b == b' ')
        .map(|b| *b as char)
        .collect();
    let text = text.trim().to_string();
    (!text.is_empty()).then_some(text)
}

fn serial(bytes: &[u8]) -> Option<String> {
    if bytes.iter().all(|b| *b == 0 || *b == 0xFF) {
        return None;
    }
    Some(bytes.iter().map(|b| format!("{b:02X}")).collect())
}

/// Nome do fabricante pelo código JEP106 (byte de continuação com paridade
/// e código). Desconhecido vira `JEDEC 0xCCMM`.
pub fn jedec_manufacturer(continuation: u8, code: u8) -> Option<String> {
    if code == 0 || code == 0xFF {
        return None;
    }
    // O bit 7 é paridade; o banco é o número de continuações (0x7F) + 1.
    let bank = continuation & 0x7F;
    let name = match (bank, code & 0x7F) {
        (0, 0x2C) => "Micron",
        (0, 0x4E) => "Samsung",
        (0, 0x2D) => "SK hynix",
        (1, 0x18) => "Kingston",
        (2, 0x1E) => "Corsair",
        (3, 0x0B) => "Nanya",
        (4, 0x4B) => "ADATA",
        (4, 0x4D) => "G.Skill",
        (4, 0x6F) => "Team Group",
        (5, 0x1B) => "Crucial",
        _ => return Some(format!("JEDEC 0x{continuation:02X}{code:02X}")),
    };
    Some(name.to_string())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn put_ascii(spd: &mut [u8], start: usize, len: usize, text: &str) {
        let mut field = text.as_bytes().to_vec();
        field.resize(len, b' ');
        spd[start..start + len].copy_from_slice(&field);
    }

    /// DDR4 UDIMM 8 GB, 8 Gb x8 single rank, JEDEC 2133 (tCK 938 ps pelo
    /// ajuste fino), Corsair, como num kit CMK16GX4M2B3200C16.
    pub fn ddr4_udimm_corsair() -> Vec<u8> {
        let mut spd = vec![0u8; 512];
        spd[2] = 0x0C;
        spd[3] = 0x02;
        spd[4] = 0x45;
        spd[6] = 0x00;
        spd[11] = 0x03;
        spd[12] = 0x01;
        spd[13] = 0x03;
        spd[18] = 0x08;
        spd[125] = (-62i8) as u8;
        spd[320] = 0x02;
        spd[321] = 0x9E;
        put_ascii(&mut spd, 329, 20, "CMK16GX4M2B3200C16");
        spd
    }

    /// DDR4 RDIMM ECC 64 GB, 16 Gb x4 dual rank, 3200, Samsung.
    pub fn ddr4_rdimm_ecc_samsung() -> Vec<u8> {
        let mut spd = vec![0u8; 512];
        spd[2] = 0x0C;
        spd[3] = 0x01;
        spd[4] = 0x06;
        spd[11] = 0x03;
        spd[12] = 0x08;
        spd[13] = 0x0B;
        spd[18] = 0x05;
        spd[320] = 0x80;
        spd[321] = 0xCE;
        spd[325..329].copy_from_slice(&[0x03, 0x1A, 0x2B, 0x3C]);
        put_ascii(&mut spd, 329, 20, "M393A8G40AB2-CWE");
        spd
    }

    /// DDR5 UDIMM 16 GB, 16 Gb x8 single rank, dois subcanais de 32 bits,
    /// JEDEC 4800 (416 ps), Kingston.
    pub fn ddr5_udimm_kingston() -> Vec<u8> {
        let mut spd = vec![0u8; 1024];
        spd[2] = 0x12;
        spd[3] = 0x02;
        spd[4] = 0x04;
        spd[6] = 0x20;
        spd[20] = 0xA0;
        spd[21] = 0x01;
        spd[234] = 0x00;
        spd[235] = 0x22;
        spd[512] = 0x01;
        spd[513] = 0x98;
        spd[517..521].copy_from_slice(&[0x12, 0x34, 0x56, 0x78]);
        put_ascii(&mut spd, 521, 30, "KF556C40-16");
        spd
    }

    #[test]
    fn ddr4_udimm_com_ajuste_fino_do_tck() {
        let module = parse_spd(&ddr4_udimm_corsair()).expect("DDR4");
        assert_eq!(module.memory_type, "DDR4");
        assert_eq!(module.form_factor, Some("DIMM"));
        assert_eq!(module.size_bytes, 8 * GIB);
        assert_eq!(module.speed_mts, Some(2133));
        assert_eq!(module.manufacturer.as_deref(), Some("Corsair"));
        assert_eq!(module.part_number.as_deref(), Some("CMK16GX4M2B3200C16"));
        assert_eq!(module.serial, None, "serial zerado não é serial");
        assert_eq!(module.data_width, Some(64));
        assert_eq!(module.total_width, Some(64));
        assert_eq!(module.voltage_v, Some(1.2));
    }

    #[test]
    fn ddr4_rdimm_ecc_dual_rank() {
        let module = parse_spd(&ddr4_rdimm_ecc_samsung()).expect("DDR4");
        assert_eq!(module.form_factor, Some("RDIMM"));
        assert_eq!(module.size_bytes, 64 * GIB);
        assert_eq!(module.speed_mts, Some(3200));
        assert_eq!(module.manufacturer.as_deref(), Some("Samsung"));
        assert_eq!(module.serial.as_deref(), Some("031A2B3C"));
        assert_eq!(module.data_width, Some(64));
        assert_eq!(module.total_width, Some(72));
    }

    #[test]
    fn ddr5_udimm_com_dois_subcanais() {
        let module = parse_spd(&ddr5_udimm_kingston()).expect("DDR5");
        assert_eq!(module.memory_type, "DDR5");
        assert_eq!(module.form_factor, Some("DIMM"));
        assert_eq!(module.size_bytes, 16 * GIB);
        assert_eq!(module.speed_mts, Some(4800));
        assert_eq!(module.manufacturer.as_deref(), Some("Kingston"));
        assert_eq!(module.part_number.as_deref(), Some("KF556C40-16"));
        assert_eq!(module.serial.as_deref(), Some("12345678"));
        assert_eq!(module.data_width, Some(64));
        assert_eq!(module.total_width, Some(64));
        assert_eq!(module.voltage_v, Some(1.1));
    }

    #[test]
    fn tipos_desconhecidos_e_eeprom_curto() {
        let mut ddr3 = vec![0u8; 256];
        ddr3[2] = 0x0B;
        assert_eq!(parse_spd(&ddr3), None);
        assert_eq!(parse_spd(&[0u8; 4]), None);
        let mut short_ddr5 = ddr5_udimm_kingston();
        short_ddr5.truncate(512);
        assert_eq!(parse_spd(&short_ddr5), None);
    }

    #[test]
    fn fabricantes_jedec() {
        assert_eq!(jedec_manufacturer(0x80, 0xCE).as_deref(), Some("Samsung"));
        assert_eq!(jedec_manufacturer(0x80, 0xAD).as_deref(), Some("SK hynix"));
        assert_eq!(jedec_manufacturer(0x80, 0x2C).as_deref(), Some("Micron"));
        assert_eq!(jedec_manufacturer(0x01, 0x98).as_deref(), Some("Kingston"));
        assert_eq!(jedec_manufacturer(0x04, 0xCD).as_deref(), Some("G.Skill"));
        assert_eq!(jedec_manufacturer(0x85, 0x9B).as_deref(), Some("Crucial"));
        assert_eq!(
            jedec_manufacturer(0x07, 0x12).as_deref(),
            Some("JEDEC 0x0712")
        );
        assert_eq!(jedec_manufacturer(0x00, 0x00), None);
    }
}
