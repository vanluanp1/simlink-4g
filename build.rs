use std::{path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/simlink.ico");
    println!("cargo:rerun-if-changed=assets/app.rc");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("app.o");
    assert!(Command::new("windres")
        .args(["-i", "assets/app.rc", "-O", "coff", "-o"])
        .arg(&out)
        .status()
        .expect("Cần windres trên PATH")
        .success());
    println!("cargo:rustc-link-arg={}", out.display());
}
