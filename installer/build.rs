//! Встраивает собранную dinput8.dll в установщик.
//! Путь берётся из ER_MENU_DLL, иначе — target/release/dinput8.dll.
//! Если DLL нет, встраивается пустой файл, и установщик сообщит, что собран без мода.

use std::path::PathBuf;
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-env-changed=ER_MENU_DLL");
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let src = env::var("ER_MENU_DLL")
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest.join("../target/release/dinput8.dll"));
    println!("cargo:rerun-if-changed={}", src.display());

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("dinput8.dll");
    match fs::read(&src) {
        Ok(bytes) => fs::write(&out, bytes).unwrap(),
        Err(_) => {
            println!("cargo:warning=dinput8.dll not found at {}, embedding an empty file", src.display());
            fs::write(&out, []).unwrap();
        },
    }
}
