//! Parser da tabela SMBIOS crua (`GetSystemFirmwareTable('RSMB')`), só o
//! tipo 17 (Memory Device). Dá rank e tensões mínima/máxima, que o
//! `Win32_PhysicalMemory` não expõe. Campos seguem a DSP0134 3.x.

/// Um slot de memória populado, como o firmware descreve.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MemoryDevice {
    pub device_locator: Option<String>,
    pub bank_locator: Option<String>,
    pub size_mb: Option<u64>,
    pub speed_mts: Option<u32>,
    pub configured_speed_mts: Option<u32>,
    pub rank: Option<u8>,
    pub min_voltage_mv: Option<u16>,
    pub max_voltage_mv: Option<u16>,
    pub configured_voltage_mv: Option<u16>,
}

/// `raw` é o buffer inteiro do `RSMB`: cabeçalho `RawSMBIOSData` de 8 bytes
/// (o tamanho da tabela fica em `raw[4..8]`) seguido das estruturas.
pub fn parse_memory_devices(raw: &[u8]) -> Vec<MemoryDevice> {
    const HEADER: usize = 8;
    const MEMORY_DEVICE: u8 = 17;
    const END_OF_TABLE: u8 = 127;

    let Some(declared) = raw.get(4..8).and_then(|b| b.try_into().ok()) else {
        return Vec::new();
    };
    let declared = u32::from_le_bytes(declared) as usize;
    let table = &raw[HEADER.min(raw.len())..];
    let mut rest = &table[..declared.min(table.len())];

    let mut devices = Vec::new();
    while let Some((structure, next)) = next_structure(rest) {
        if structure.kind == END_OF_TABLE {
            break;
        }
        if structure.kind == MEMORY_DEVICE {
            if let Some(device) = parse_type17(structure.formatted, &structure.strings) {
                devices.push(device);
            }
        }
        rest = next;
    }
    devices
}

struct Structure<'a> {
    kind: u8,
    formatted: &'a [u8],
    strings: Vec<&'a str>,
}

/// Separa a próxima estrutura do resto da tabela. As strings vêm depois da
/// área formatada e terminam com NUL duplo.
fn next_structure(table: &[u8]) -> Option<(Structure<'_>, &[u8])> {
    let kind = *table.first()?;
    let length = usize::from(*table.get(1)?);
    if length < 4 {
        return None;
    }
    let formatted = table.get(..length)?;
    let tail = &table[length..];
    let end = tail.windows(2).position(|pair| pair == [0, 0])?;
    let strings = tail[..end]
        .split(|&b| b == 0)
        .map(|s| std::str::from_utf8(s).unwrap_or(""))
        .collect();
    let structure = Structure {
        kind,
        formatted,
        strings,
    };
    Some((structure, &tail[end + 2..]))
}

fn parse_type17(s: &[u8], strings: &[&str]) -> Option<MemoryDevice> {
    let byte = |offset: usize| s.get(offset).copied();
    let word = |offset: usize| {
        s.get(offset..offset + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
    };
    let dword = |offset: usize| {
        s.get(offset..offset + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let text = |offset: usize| {
        let index = usize::from(byte(offset)?);
        let value = strings.get(index.checked_sub(1)?)?.trim();
        (!value.is_empty()).then(|| value.to_string())
    };
    // 0xFFFF manda ler o campo estendido de 32 bits; 0 é desconhecido.
    let speed = |short: usize, extended: usize| match word(short)? {
        0 => None,
        0xFFFF => dword(extended).filter(|v| *v > 0),
        value => Some(u32::from(value)),
    };
    let millivolts = |offset: usize| word(offset).filter(|v| *v > 0);

    let size_mb = match word(0x0C)? {
        0 => return None, // slot vazio
        0xFFFF => None,
        0x7FFF => dword(0x1C).map(|mb| u64::from(mb & 0x7FFF_FFFF)),
        value if value & 0x8000 != 0 => Some(u64::from(value & 0x7FFF) / 1024),
        value => Some(u64::from(value)),
    };

    Some(MemoryDevice {
        device_locator: text(0x10),
        bank_locator: text(0x11),
        size_mb,
        speed_mts: speed(0x15, 0x54),
        configured_speed_mts: speed(0x20, 0x58),
        rank: byte(0x1B).map(|a| a & 0x0F).filter(|r| *r > 0),
        min_voltage_mv: millivolts(0x22),
        max_voltage_mv: millivolts(0x24),
        configured_voltage_mv: millivolts(0x26),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Monta uma estrutura tipo 17 SMBIOS 3.3 (0x5C bytes) com as strings.
    fn type17(size: u16, speed: u16, configured: u16, attributes: u8, strings: &[&str]) -> Vec<u8> {
        let mut s = vec![0u8; 0x5C];
        s[0] = 17;
        s[1] = 0x5C;
        s[0x0C..0x0E].copy_from_slice(&size.to_le_bytes());
        s[0x10] = 1; // device locator
        s[0x11] = 2; // bank locator
        s[0x12] = 0x22; // DDR5
        s[0x15..0x17].copy_from_slice(&speed.to_le_bytes());
        s[0x17] = 3; // fabricante
        s[0x1B] = attributes;
        s[0x20..0x22].copy_from_slice(&configured.to_le_bytes());
        s[0x22..0x24].copy_from_slice(&1100u16.to_le_bytes());
        s[0x24..0x26].copy_from_slice(&1350u16.to_le_bytes());
        s[0x26..0x28].copy_from_slice(&1100u16.to_le_bytes());
        for text in strings {
            s.extend_from_slice(text.as_bytes());
            s.push(0);
        }
        if strings.is_empty() {
            s.push(0);
        }
        s.push(0);
        s
    }

    fn raw_table(structures: &[Vec<u8>]) -> Vec<u8> {
        let body: Vec<u8> = structures.concat();
        let mut raw = vec![0, 3, 3, 0];
        raw.extend_from_slice(&(body.len() as u32).to_le_bytes());
        raw.extend_from_slice(&body);
        raw
    }

    fn other_structure(kind: u8) -> Vec<u8> {
        let mut s = vec![0u8; 8];
        s[0] = kind;
        s[1] = 8;
        s.extend_from_slice(b"texto\0\0");
        s
    }

    fn end_of_table() -> Vec<u8> {
        vec![127, 4, 0, 0, 0, 0]
    }

    #[test]
    fn le_slot_ddr5_com_rank_e_tensoes() {
        let raw = raw_table(&[
            other_structure(0),
            type17(16384, 5600, 4800, 0x02, &["DIMM_A1", "BANK 0", "Kingston"]),
            end_of_table(),
        ]);
        let devices = parse_memory_devices(&raw);
        assert_eq!(devices.len(), 1);
        let dimm = &devices[0];
        assert_eq!(dimm.device_locator.as_deref(), Some("DIMM_A1"));
        assert_eq!(dimm.bank_locator.as_deref(), Some("BANK 0"));
        assert_eq!(dimm.size_mb, Some(16384));
        assert_eq!(dimm.speed_mts, Some(5600));
        assert_eq!(dimm.configured_speed_mts, Some(4800));
        assert_eq!(dimm.rank, Some(2));
        assert_eq!(dimm.min_voltage_mv, Some(1100));
        assert_eq!(dimm.max_voltage_mv, Some(1350));
        assert_eq!(dimm.configured_voltage_mv, Some(1100));
    }

    #[test]
    fn slot_vazio_fica_de_fora() {
        let raw = raw_table(&[
            type17(0, 0, 0, 0, &["DIMM_A2", "BANK 1"]),
            type17(8192, 3200, 3200, 0x01, &["DIMM_B1", "BANK 2"]),
        ]);
        let devices = parse_memory_devices(&raw);
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].device_locator.as_deref(), Some("DIMM_B1"));
    }

    #[test]
    fn tamanho_e_velocidade_estendidos() {
        let mut dimm = type17(0x7FFF, 0xFFFF, 0xFFFF, 0, &["DIMM 0"]);
        dimm[0x1C..0x20].copy_from_slice(&65536u32.to_le_bytes());
        dimm[0x54..0x58].copy_from_slice(&8000u32.to_le_bytes());
        dimm[0x58..0x5C].copy_from_slice(&7200u32.to_le_bytes());
        let devices = parse_memory_devices(&raw_table(&[dimm]));
        assert_eq!(devices[0].size_mb, Some(65536));
        assert_eq!(devices[0].speed_mts, Some(8000));
        assert_eq!(devices[0].configured_speed_mts, Some(7200));
        assert_eq!(devices[0].rank, None);
        assert_eq!(devices[0].bank_locator, None);
    }

    #[test]
    fn tamanho_em_kb_e_estrutura_antiga_sem_tensoes() {
        // SMBIOS 2.3: só até a velocidade (0x17 bytes); bit 15 = KB.
        let mut old = vec![0u8; 0x17];
        old[0] = 17;
        old[1] = 0x17;
        old[0x0C..0x0E].copy_from_slice(&(0x8000u16 | 512).to_le_bytes());
        old[0x15..0x17].copy_from_slice(&533u16.to_le_bytes());
        old.extend_from_slice(&[0, 0]);
        let devices = parse_memory_devices(&raw_table(&[old]));
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].size_mb, Some(0));
        assert_eq!(devices[0].speed_mts, Some(533));
        assert_eq!(devices[0].configured_speed_mts, None);
        assert_eq!(devices[0].min_voltage_mv, None);
    }

    #[test]
    fn tabela_truncada_nao_entra_em_panico() {
        let raw = raw_table(&[type17(8192, 3200, 3200, 1, &["DIMM 0"])]);
        for cut in 0..raw.len() {
            let _ = parse_memory_devices(&raw[..cut]);
        }
        assert!(parse_memory_devices(&[]).is_empty());
        // Cabeçalho mentindo o tamanho da tabela.
        let mut liar = raw.clone();
        liar[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(parse_memory_devices(&liar).len(), 1);
    }
}
