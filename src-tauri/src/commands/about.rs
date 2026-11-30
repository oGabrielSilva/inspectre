/// Avisos de licença de terceiros embutidos no binário (também vão como
/// arquivo no bundle). A BSD-3-Clause do `pci.ids` exige reproduzir o aviso
/// de copyright, as condições e o disclaimer junto com a distribuição binária.
const THIRD_PARTY_NOTICES: &str = include_str!("../../data/THIRD-PARTY-NOTICES.txt");

#[tauri::command]
pub fn third_party_notices() -> &'static str {
    THIRD_PARTY_NOTICES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avisos_trazem_a_bsd_3_completa_do_pci_ids() {
        let text = third_party_notices();
        assert!(text.contains("pci.ids"));
        assert!(text.contains("Copyright (c) Martin Mares and Albert Pool"));
        for clause in [
            "Redistributions of source code must retain the above copyright",
            "Redistributions in binary form must reproduce the above copyright",
            "Neither the name of the copyright holder nor the names of its",
            "THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS",
        ] {
            assert!(text.contains(clause), "faltou: {clause}");
        }
    }

    #[test]
    fn avisos_trazem_os_modulos_do_pawnio_e_a_lgpl_completa() {
        let text = third_party_notices();
        assert!(text.contains("PawnIO.Modules 0.2.12"));
        assert!(text.contains("Copyright (C) 2025 namazso <admin@namazso.eu>"));
        assert!(text.contains("Copyright (C) 2025 Steve-Tech <me@stevetech.au>"));
        assert!(text.contains("PawnIO.Modules-0.2.12-source.zip"));
        assert!(text.contains("https://github.com/namazso/PawnIO.Modules/tree/0.2.12"));
        for clause in [
            "GNU LESSER GENERAL PUBLIC LICENSE",
            "Version 2.1, February 1999",
            "NO WARRANTY",
            "END OF TERMS AND CONDITIONS",
        ] {
            assert!(text.contains(clause), "faltou: {clause}");
        }
    }

    #[test]
    fn avisos_trazem_as_fontes_empacotadas_e_a_ofl_completa() {
        let text = third_party_notices();
        assert!(text.contains("Google Sans Flex"));
        assert!(text.contains("Copyright 2015 Google LLC. All Rights Reserved."));
        assert!(text.contains("Google Sans Code"));
        assert!(text.contains("Copyright 2025 The Google Sans Code Project Authors"));
        for clause in [
            "SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007",
            "PERMISSION & CONDITIONS",
            "TERMINATION",
            "DISCLAIMER",
        ] {
            assert!(text.contains(clause), "faltou: {clause}");
        }
    }

    #[test]
    fn avisos_trazem_os_icones_do_lucide_e_a_isc() {
        let text = third_party_notices();
        assert!(text.contains("Lucide"));
        assert!(text.contains("ISC License"));
        assert!(text.contains("Permission to use, copy, modify, and/or distribute this software"));
    }
}
