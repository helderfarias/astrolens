#[cfg(windows)]
fn main() {
    use std::{env, fs, path::PathBuf};

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let icon = root.join("assets/AstroLens.ico");
    let template = root.join("packaging/windows/astrolens.rc");
    println!("cargo:rerun-if-changed={}", icon.display());
    println!("cargo:rerun-if-changed={}", template.display());

    let version = env!("CARGO_PKG_VERSION");
    let resource = fs::read_to_string(template)
        .expect("Windows resource template")
        .replace("@ICON@", &icon.to_string_lossy().replace('\\', "/"))
        .replace("@VERSION@", version)
        .replace("@VERSION_TUPLE@", &version.replace('.', ","));
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("astrolens.rc");
    fs::write(&output, resource).expect("Windows resource file");
    embed_resource::compile(output, embed_resource::NONE)
        .manifest_required()
        .expect("AstroLens Windows resources");
}

#[cfg(not(windows))]
fn main() {}
