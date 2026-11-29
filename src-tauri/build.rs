use std::path::Path;

/// Módulos do PawnIO.Modules embutidos no binário, se presentes em
/// `pawnio-modules/`. Ver `src/probes/advanced/blobs.rs`.
const PAWNIO_MODULES: &[(&str, &str)] = &[
    ("INTEL_MSR", "IntelMSR.bin"),
    ("AMD_FAMILY_17", "AMDFamily17.bin"),
    ("SMBUS_I801", "SmbusI801.bin"),
    ("SMBUS_PIIX4", "SmbusPIIX4.bin"),
];

/// Com `INSPECTRE_REQUIRE_PAWNIO_MODULES=1` (job x64 do release), faltar um
/// módulo é erro de build, para nenhuma release sair sem eles.
const REQUIRE_ENV: &str = "INSPECTRE_REQUIRE_PAWNIO_MODULES";

fn embed_pawnio_modules() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let dir = Path::new(&manifest).join("pawnio-modules");
    // A pasta é observada inteira: o Cargo varre o conteúdo e reroda o script
    // quando um `.bin` aparece, some ou muda.
    println!("cargo:rerun-if-changed={}", dir.display());
    println!("cargo:rerun-if-env-changed={REQUIRE_ENV}");
    let required = std::env::var(REQUIRE_ENV).is_ok_and(|v| v == "1");

    let mut code = String::new();
    let mut missing = Vec::new();
    for (constant, file) in PAWNIO_MODULES {
        let path = dir.join(file);
        if path.is_file() {
            code.push_str(&format!(
                "pub const {constant}: Option<&[u8]> = Some(include_bytes!({:?}));\n",
                path.display().to_string()
            ));
        } else {
            missing.push(*file);
            code.push_str(&format!("pub const {constant}: Option<&[u8]> = None;\n"));
        }
    }
    if required && !missing.is_empty() {
        panic!(
            "{REQUIRE_ENV}=1, mas faltam módulos em {}: {}. Rode scripts/fetch-pawnio-modules.sh.",
            dir.display(),
            missing.join(", ")
        );
    }

    // Só reescreve quando muda, para não invalidar a compilação do crate à toa.
    let out = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("pawnio_blobs.rs");
    if std::fs::read_to_string(&out).ok().as_deref() != Some(code.as_str()) {
        std::fs::write(&out, code).expect("pawnio_blobs.rs");
    }
}

fn main() {
    embed_pawnio_modules();
    tauri_build::build()
}
