//! Bakes a level file and a settings file into the executable when asked to.
//!
//! `BOXWORKS_LEVELS=path` embeds that level collection; `BOXWORKS_CONFIG=path` embeds those settings.
//! Without them the game reads `levels.sok` and `boxworks.cfg` from disk as usual. `build.sh` sets both.

use std::path::PathBuf;

fn embed(var: &str) -> Option<PathBuf> {
    println!("cargo:rerun-if-env-changed={var}");
    let value = std::env::var_os(var).filter(|v| !v.is_empty())?;
    let path = std::fs::canonicalize(&value).unwrap_or_else(|e| panic!("{var}={}: {e}", PathBuf::from(&value).display()));
    println!("cargo:rerun-if-changed={}", path.display());
    Some(path)
}

fn main() {
    let mut out = String::new();
    match embed("BOXWORKS_LEVELS") {
        Some(path) => {
            let name = path.file_name().map_or("LEVELS".into(), |n| n.to_string_lossy().to_uppercase());
            out += &format!("pub const LEVELS: Option<(&str, &str)> = Some(({name:?}, include_str!({:?})));\n", path.display().to_string());
        }
        None => out += "pub const LEVELS: Option<(&str, &str)> = None;\n",
    }
    match embed("BOXWORKS_CONFIG") {
        Some(path) => out += &format!("pub const CONFIG: Option<&str> = Some(include_str!({:?}));\n", path.display().to_string()),
        None => out += "pub const CONFIG: Option<&str> = None;\n",
    }
    let dest = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("bundled.rs");
    std::fs::write(dest, out).unwrap();
}
