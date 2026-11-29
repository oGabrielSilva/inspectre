/// Codinome da microarquitetura e processo de fabricação, vindos de tabela.
/// O CPUID não informa nenhum dos dois: o processo é o nó comercial do
/// fabricante, em nm (Intel 7 aparece como 10 nm).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Codename {
    pub name: &'static str,
    pub process_nm: Option<u16>,
}

const fn known(name: &'static str, process_nm: u16) -> Option<Codename> {
    Some(Codename {
        name,
        process_nm: Some(process_nm),
    })
}

pub fn lookup(vendor: &str, family: u8, model: u8, stepping: u8) -> Option<Codename> {
    match vendor {
        "GenuineIntel" => intel_codename(family, model, stepping),
        "AuthenticAMD" | "HygonGenuine" => amd_codename(family, model),
        _ => None,
    }
}

fn intel_codename(family: u8, model: u8, stepping: u8) -> Option<Codename> {
    if family != 0x06 {
        return None;
    }
    match model {
        0x1A | 0x1E | 0x1F | 0x2E => known("Nehalem", 45),
        0x25 | 0x2C | 0x2F => known("Westmere", 32),
        0x2A => known("Sandy Bridge", 32),
        0x2D => known("Sandy Bridge-E", 32),
        0x3A => known("Ivy Bridge", 22),
        0x3E => known("Ivy Bridge-E", 22),
        0x3C | 0x45 | 0x46 => known("Haswell", 22),
        0x3F => known("Haswell-E", 22),
        0x3D | 0x47 => known("Broadwell", 14),
        0x4F | 0x56 => known("Broadwell-E", 14),
        0x4E | 0x5E => known("Skylake", 14),
        0x55 => known("Skylake-SP / Cascade Lake", 14),
        0x8E => match stepping {
            0x09 => known("Kaby Lake / Amber Lake", 14),
            0x0A => known("Kaby Lake R", 14),
            0x0B => known("Whiskey Lake", 14),
            0x0C => known("Comet Lake", 14),
            _ => known("Kaby Lake", 14),
        },
        0x9E => match stepping {
            0x09 => known("Kaby Lake", 14),
            0x0A | 0x0B => known("Coffee Lake", 14),
            0x0C | 0x0D => known("Coffee Lake Refresh", 14),
            _ => known("Coffee Lake", 14),
        },
        0xA5 | 0xA6 => known("Comet Lake", 14),
        0x66 => known("Cannon Lake", 10),
        0x7D | 0x7E => known("Ice Lake", 10),
        0x6A | 0x6C => known("Ice Lake-SP", 10),
        0x8C | 0x8D => known("Tiger Lake", 10),
        0xA7 => known("Rocket Lake", 14),
        0x97 | 0x9A => known("Alder Lake", 10),
        0xBE => known("Alder Lake-N", 10),
        0xB7 | 0xBA | 0xBF => known("Raptor Lake", 10),
        0x8F => known("Sapphire Rapids", 10),
        0xCF => known("Emerald Rapids", 10),
        0xAA | 0xAC => known("Meteor Lake", 7),
        0xB5 | 0xC5 | 0xC6 => known("Arrow Lake", 3),
        0xBD => known("Lunar Lake", 3),
        0xCC => Some(Codename {
            name: "Panther Lake",
            process_nm: None,
        }),
        0x37 => known("Bay Trail", 22),
        0x4C => known("Cherry Trail / Braswell", 14),
        0x5C => known("Apollo Lake", 14),
        0x7A => known("Gemini Lake", 14),
        0x96 => known("Elkhart Lake", 10),
        0x9C => known("Jasper Lake", 10),
        _ => None,
    }
}

fn amd_codename(family: u8, model: u8) -> Option<Codename> {
    match (family, model) {
        (0x15, 0x00..=0x0F) => known("Bulldozer / Piledriver", 32),
        (0x15, 0x10..=0x1F) => known("Trinity / Richland", 32),
        (0x15, 0x30..=0x3F) => known("Kaveri / Godavari", 28),
        (0x15, 0x60..=0x6F) => known("Carrizo / Bristol Ridge", 28),
        (0x15, 0x70..=0x7F) => known("Stoney Ridge", 28),
        (0x16, 0x00..=0x0F) => known("Kabini", 28),
        (0x16, 0x30..=0x3F) => known("Mullins", 28),
        (0x17, 0x01) => known("Zen / Summit Ridge", 14),
        (0x17, 0x11) => known("Zen / Raven Ridge", 14),
        (0x17, 0x20) => known("Zen / Dali", 14),
        (0x17, 0x08) => known("Zen+ / Pinnacle Ridge", 12),
        (0x17, 0x18) => known("Zen+ / Picasso", 12),
        (0x17, 0x31) => known("Zen 2 / Rome", 7),
        (0x17, 0x60) => known("Zen 2 / Renoir", 7),
        (0x17, 0x68) => known("Zen 2 / Lucienne", 7),
        (0x17, 0x71) => known("Zen 2 / Matisse", 7),
        (0x17, 0x90) => known("Zen 2 / Van Gogh", 7),
        (0x17, 0xA0) => known("Zen 2 / Mendocino", 6),
        (0x19, 0x01) => known("Zen 3 / Milan", 7),
        (0x19, 0x08) => known("Zen 3 / Chagall", 7),
        (0x19, 0x21) => known("Zen 3 / Vermeer", 7),
        (0x19, 0x50) => known("Zen 3 / Cezanne", 7),
        (0x19, 0x40) | (0x19, 0x44) => known("Zen 3+ / Rembrandt", 6),
        (0x19, 0x10) | (0x19, 0x11) => known("Zen 4 / Genoa", 5),
        (0x19, 0x18) => known("Zen 4 / Storm Peak", 5),
        (0x19, 0x61) => known("Zen 4 / Raphael", 5),
        (0x19, 0x74) | (0x19, 0x75) => known("Zen 4 / Phoenix / Hawk Point", 4),
        (0x19, 0x78) => known("Zen 4 / Phoenix 2", 4),
        (0x19, 0xA0) => known("Zen 4c / Bergamo", 5),
        (0x1A, 0x02) => known("Zen 5 / Turin", 4),
        (0x1A, 0x11) => known("Zen 5c / Turin Dense", 3),
        (0x1A, 0x20) | (0x1A, 0x24) => known("Zen 5 / Strix Point", 4),
        (0x1A, 0x44) => known("Zen 5 / Granite Ridge", 4),
        (0x1A, 0x60) => known("Zen 5 / Krackan Point", 4),
        (0x1A, 0x70) => known("Zen 5 / Strix Halo", 4),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(vendor: &str, family: u8, model: u8, stepping: u8) -> Option<&'static str> {
        lookup(vendor, family, model, stepping).map(|c| c.name)
    }

    #[test]
    fn intel_hibridos_e_processo_comercial() {
        let alder = lookup("GenuineIntel", 0x06, 0x97, 2).unwrap();
        assert_eq!(alder.name, "Alder Lake");
        assert_eq!(alder.process_nm, Some(10));
        assert_eq!(name("GenuineIntel", 0x06, 0xB7, 1), Some("Raptor Lake"));
        assert_eq!(
            lookup("GenuineIntel", 0x06, 0xAA, 4).unwrap().process_nm,
            Some(7)
        );
        assert_eq!(name("GenuineIntel", 0x06, 0xC6, 2), Some("Arrow Lake"));
        assert_eq!(name("GenuineIntel", 0x06, 0xBD, 1), Some("Lunar Lake"));
    }

    #[test]
    fn intel_kaby_e_coffee_lake_desempatam_pelo_stepping() {
        assert_eq!(name("GenuineIntel", 0x06, 0x9E, 9), Some("Kaby Lake"));
        assert_eq!(name("GenuineIntel", 0x06, 0x9E, 10), Some("Coffee Lake"));
        assert_eq!(
            name("GenuineIntel", 0x06, 0x9E, 13),
            Some("Coffee Lake Refresh")
        );
        assert_eq!(name("GenuineIntel", 0x06, 0x8E, 11), Some("Whiskey Lake"));
    }

    #[test]
    fn intel_antigos_e_atom() {
        assert_eq!(
            lookup("GenuineIntel", 0x06, 0x2A, 7),
            Some(Codename {
                name: "Sandy Bridge",
                process_nm: Some(32)
            })
        );
        assert_eq!(name("GenuineIntel", 0x06, 0x3A, 9), Some("Ivy Bridge"));
        assert_eq!(name("GenuineIntel", 0x06, 0x9C, 0), Some("Jasper Lake"));
    }

    #[test]
    fn amd_zen_por_familia_e_modelo() {
        // Ryzen 8040 (Hawk Point) reporta o mesmo modelo 0x75 do Phoenix: o
        // CPUID não separa os dois.
        let phoenix = lookup("AuthenticAMD", 0x19, 0x75, 2).unwrap();
        assert_eq!(phoenix.name, "Zen 4 / Phoenix / Hawk Point");
        assert_eq!(phoenix.process_nm, Some(4));
        assert_eq!(name("AuthenticAMD", 0x19, 0x61, 2), Some("Zen 4 / Raphael"));
        assert_eq!(
            name("AuthenticAMD", 0x1A, 0x44, 0),
            Some("Zen 5 / Granite Ridge")
        );
        assert_eq!(name("AuthenticAMD", 0x17, 0x71, 0), Some("Zen 2 / Matisse"));
        assert_eq!(
            name("AuthenticAMD", 0x15, 0x02, 0),
            Some("Bulldozer / Piledriver")
        );
    }

    #[test]
    fn desconhecidos_ficam_sem_codinome() {
        assert_eq!(lookup("GenuineIntel", 0x06, 0x01, 0), None);
        assert_eq!(lookup("GenuineIntel", 0x0F, 0x04, 0), None);
        assert_eq!(lookup("AuthenticAMD", 0x19, 0xFF, 0), None);
        // Fora do intel-family.h (Rocket Lake é só 0xA7) e sem Hawk Point
        // inventado num modelo próprio.
        assert_eq!(lookup("GenuineIntel", 0x06, 0xA8, 0), None);
        assert_eq!(lookup("AuthenticAMD", 0x19, 0x7C, 0), None);
        assert_eq!(lookup("CentaurHauls", 0x06, 0x0F, 0), None);
    }
}
