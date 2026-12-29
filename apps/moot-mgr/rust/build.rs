// build.rs — composes the served dashboard app.js from the parts that
// `Sources/MootManager/DashboardAssets/app.parts` lists, into `OUT_DIR/app.js`, and writes
// `OUT_DIR/atlas_modules.rs`, the table of the modules (under atlas/ and area/) that
// `Sources/MootManager/DashboardAssets/atlas.list` lists; `src/static_assets/asset_for.rs` embeds both.
//
// S-554: there is one list of parts and one list of served modules, and both ports serve the
// same bytes. The Swift port reads them in `gen_static_assets.sh`; this script mirrors that
// script's rules exactly: a list must end in a newline; an empty line, an absolute path, a
// `..` component, a missing file, or a file that is empty or does not end in a newline is
// refused; the parts are joined byte for byte in list order. A part must end in a newline,
// or a trailing `//` comment would swallow the next part's first line. Each listed module is
// served at "/" + its list entry.
//
// Pure std, with no shelling out, so the crate builds on Windows too: each list entry is
// split on '/' and joined one component at a time, and the generated table writes each path
// with `{:?}`, so a Windows path's backslashes are escaped.
use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    let manifest = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").ok_or("CARGO_MANIFEST_DIR is not set")?,
    );
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?);
    let assets = manifest
        .join("..")
        .join("Sources")
        .join("MootManager")
        .join("DashboardAssets");

    let mut composed = Vec::new();
    for (_, path) in list_files(&assets, "app.parts")? {
        composed.extend_from_slice(&read_listed(&path)?);
    }
    let out_path = out_dir.join("app.js");
    fs::write(&out_path, composed)
        .map_err(|e| format!("cannot write {}: {e}", out_path.display()))?;

    let mut table = String::from("const ATLAS_MODULES: &[(&str, &str)] = &[\n");
    for (entry, path) in list_files(&assets, "atlas.list")? {
        read_listed(&path)?;
        let text = path.to_str().ok_or_else(|| format!("{} is not UTF-8", path.display()))?;
        table.push_str(&format!("    ({:?}, include_str!({text:?})),\n", format!("/{entry}")));
    }
    table.push_str("];\n");
    let table_path = out_dir.join("atlas_modules.rs");
    fs::write(&table_path, table)
        .map_err(|e| format!("cannot write {}: {e}", table_path.display()))?;
    Ok(())
}

/// Each entry of the list file `name`, one per line, with its path, after the same refusals
/// as gen_static_assets.sh, asking cargo to rerun when the list or a listed file changes.
fn list_files(assets: &Path, name: &str) -> Result<Vec<(String, PathBuf)>, String> {
    let list_path = assets.join(name);
    println!("cargo:rerun-if-changed={}", list_path.display());
    let list = fs::read_to_string(&list_path)
        .map_err(|e| format!("cannot read {}: {e}", list_path.display()))?;
    let entries = list.strip_suffix('\n').ok_or_else(|| {
        format!("{} is empty or does not end in a newline", list_path.display())
    })?;
    let mut paths = Vec::new();
    for (index, entry) in entries.split('\n').enumerate() {
        let refuse = |why: &str| format!("{name} line {} ({entry:?}): {why}", index + 1);
        if entry.is_empty() {
            return Err(refuse("empty line"));
        }
        if entry.starts_with('/') {
            return Err(refuse("absolute path"));
        }
        if entry.split('/').any(|component| component == "..") {
            return Err(refuse("path with a '..' component"));
        }
        let path = entry
            .split('/')
            .fold(assets.to_path_buf(), |path, component| path.join(component));
        println!("cargo:rerun-if-changed={}", path.display());
        if !path.is_file() {
            return Err(refuse(&format!("missing file {}", path.display())));
        }
        paths.push((entry.to_string(), path));
    }
    Ok(paths)
}

/// The bytes of a listed file, refused when it is empty or does not end in a newline.
fn read_listed(path: &Path) -> Result<Vec<u8>, String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if bytes.last() != Some(&b'\n') {
        return Err(format!("{} is empty or does not end in a newline", path.display()));
    }
    Ok(bytes)
}
