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
}
