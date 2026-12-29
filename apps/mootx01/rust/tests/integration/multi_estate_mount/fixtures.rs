//! Estate and catalog fixtures made through the binary or written into the catalog file.

use serde_json::Value;

use super::commands::{run, stderr_of};
use super::scratch_tree::Scratch;
use super::serve_runs::run_bounded;

// MARK: - Fixtures and assertions

/// Register a plaintext estate `name` through the binary. The first catalog
/// touch also creates the catalog, with `default` at index zero as the active
/// estate.
pub(super) fn create_plaintext(scratch: &Scratch, name: &str) {
    let out = run(scratch, &["db", "create", name, "--no-encrypt", "--no-sensitive-tiers"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "setup: db create {name} --no-encrypt must succeed:\n{}",
        stderr_of(&out)
    );
}

/// Create a plaintext fixture with the same deadline as its serve child, so
/// fixture provisioning cannot leave a bounded refusal test waiting indefinitely.
pub(super) fn create_plaintext_bounded(scratch: &Scratch, name: &str) {
    let created = run_bounded(scratch, &["db", "create", name, "--no-encrypt", "--no-sensitive-tiers"], &[]);
    assert_eq!(created.status.and_then(|status| status.code()), Some(0),
        "setup: bounded db create {name} must succeed\nstdout:\n{}\nstderr:\n{}",
        created.stdout, created.stderr);
}

/// Delete `estate.json` from a registered estate's directory.
pub(super) fn remove_manifest(scratch: &Scratch, name: &str) {
    std::fs::remove_file(scratch.estate_dir(name).join("estate.json"))
        .expect("setup: remove estate.json");
}

pub(super) fn remove_estate_directory(scratch: &Scratch, name: &str) {
    std::fs::remove_dir_all(scratch.estate_dir(name)).expect("setup: remove the estate directory");
}

/// Write the catalog's `mounted` list, replacing whatever it held. Every name must
/// already be registered, as the kit requires when it loads the file.
pub(super) fn set_mounted(scratch: &Scratch, names: &[&str]) {
    let path = scratch.catalog_file();
    let text = std::fs::read_to_string(&path).expect("setup: read estatecatalog.json");
    let mut file: Value = serde_json::from_str(&text).expect("setup: estatecatalog.json is JSON");
    file["mounted"] = Value::from(names.to_vec());
    std::fs::write(&path, serde_json::to_vec_pretty(&file).expect("setup: encode the catalog"))
        .expect("setup: write estatecatalog.json");
}

/// The names the catalog file lists under `mounted`, in file order. An absent key
/// reads as no names, as the kit writes it only when the list is non-empty.
pub(super) fn mounted_in_file(scratch: &Scratch) -> Vec<String> {
    let text = std::fs::read_to_string(scratch.catalog_file()).expect("read estatecatalog.json");
    let file: Value = serde_json::from_str(&text).expect("estatecatalog.json is JSON");
    match file.get("mounted") {
        None => Vec::new(),
        Some(list) => list
            .as_array()
            .expect("mounted is an array")
            .iter()
            .map(|name| name.as_str().expect("a mounted name is a string").to_string())
            .collect(),
    }
}

/// The catalog file's bytes. A command that must not write the catalog is checked
/// by comparing these before and after.
pub(super) fn catalog_bytes(scratch: &Scratch) -> Vec<u8> {
    std::fs::read(scratch.catalog_file()).expect("read estatecatalog.json")
}

/// The default location line of `db list`: `<config>/databases`.
pub(super) fn default_location(scratch: &Scratch) -> String {
    scratch.databases().display().to_string()
}
