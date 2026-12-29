//! The obsidian tests' shared helpers: the vector loader and the parity assertion.

use crate::obsidian::{normalize_vector_entry, parse_status, to_canonical_json};

/// Resolve the path to an obsidian vector file relative to the crate root.
///
/// Vector files live at apps/mootx01/testdata/obsidian-vectors/ relative to
/// the workspace root. From inside the crate at apps/mootx01/rust/ we go up
/// one level (to apps/mootx01/), then descend into testdata/obsidian-vectors/.
pub(super) fn vector_path(name: &str) -> std::path::PathBuf {
    // CARGO_MANIFEST_DIR is apps/mootx01/rust when running tests.
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest.join("..").join("testdata").join("obsidian-vectors").join(name)
}

/// Load and parse a vector file; return as a serde_json::Value (must be an array).
pub(super) fn load_vector_array(filename: &str) -> serde_json::Value {
    let path = vector_path(filename);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read vector {}: {}", path.display(), e));
    serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("failed to parse vector {}: {}", filename, e))
}

/// Core parity assertion for a single vector file.
///
/// For each entry in the file:
///   1. Normalise the entry (sort keys, strip _comment) → expected JSON.
///   2. Parse the entry into an ObsidianStatus.
///   3. Serialise to canonical JSON via to_canonical_json → got JSON.
///   4. Assert byte-identical output.
pub(super) fn assert_vector_parity(filename: &str) {
    let array = load_vector_array(filename);
    let entries = array.as_array()
        .unwrap_or_else(|| panic!("vector {} is not a JSON array", filename));

    for (idx, entry) in entries.iter().enumerate() {
        // Expected: the entry as it appears in the vector, minus _comment,
        // with keys sorted so comparison is key-order-independent.
        let expected_val = normalize_vector_entry(entry.clone());
        let expected_json = serde_json::to_string(&expected_val)
            .unwrap_or_else(|e| panic!("failed to serialise expected entry {}[{}]: {}", filename, idx, e));

        // Actual: parse to ObsidianStatus then re-serialise.
        let status = parse_status(entry)
            .unwrap_or_else(|| panic!(
                "parse_status returned None for {}[{}] (state={:?})",
                filename, idx, entry["state"]
            ));
        let got_val = to_canonical_json(&status);
        let got_json = serde_json::to_string(&got_val)
            .unwrap_or_else(|e| panic!("failed to serialise got entry {}[{}]: {}", filename, idx, e));

        assert_eq!(
            got_json, expected_json,
            "parity failure for {}[{}]\n  GOT:      {}\n  EXPECTED: {}",
            filename, idx, got_json, expected_json,
        );
    }
}
