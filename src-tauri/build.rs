use std::path::Path;

/// Módulos do PawnIO.Modules embutidos no binário, se presentes em
/// `pawnio-modules/`. Ver `src/probes/advanced/blobs.rs`.
const PAWNIO_MODULES: &[(&str, &str)] = &[
    ("INTEL_MSR", "IntelMSR.bin"),
    ("AMD_FAMILY_17", "AMDFamily17.bin"),
    ("SMBUS_I801", "SmbusI801.bin"),
    ("SMBUS_PIIX4", "SmbusPIIX4.bin"),
];

fn embed_pawnio_modules() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let dir = Path::new(&manifest).join("pawnio-modules");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut code = String::new();
    for (constant, file) in PAWNIO_MODULES {
        let path = dir.join(file);
        println!("cargo:rerun-if-changed={}", path.display());
        if path.is_file() {
            code.push_str(&format!(
                "pub const {constant}: Option<&[u8]> = Some(include_bytes!({:?}));\n",
                path.display().to_string()
            ));
        } else {
            code.push_str(&format!("pub const {constant}: Option<&[u8]> = None;\n"));
        }
    }
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    std::fs::write(Path::new(&out).join("pawnio_blobs.rs"), code).expect("pawnio_blobs.rs");
}

fn main() {
    embed_pawnio_modules();
    tauri_build::build()
}
