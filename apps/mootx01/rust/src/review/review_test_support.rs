//! The review tests' shared helpers: the vector loader and the parity assertion.

use crate::review::{drawers_from_vector, generate_session, normalize_json, ReviewKind};

/// Resolve the path to a review vector file relative to the crate root.
///
/// The vector files live at apps/mootx01/testdata/review-vectors/ relative
/// to the workspace root (the directory containing apps/). From inside the
/// crate at apps/mootx01/rust/, we go up one level (to apps/mootx01/).
pub(super) fn vector_path(name: &str) -> std::path::PathBuf {
    // CARGO_MANIFEST_DIR is apps/mootx01/rust when running tests.
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest.join("..").join("testdata").join("review-vectors").join(name)
}

/// Load, parse, and return a vector file as a serde_json::Value.
pub(super) fn load_vector(filename: &str) -> serde_json::Value {
    let path = vector_path(filename);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read vector {}: {}", path.display(), e));
    serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("failed to parse vector {}: {}", filename, e))
}

/// Core parity assertion: run the engine against the vector's drawers and now,
/// then compare canonical JSON against the vector's expectedSession.
///
/// Both sides are normalized to sorted-key compact JSON before comparison
/// so the test is independent of whitespace in the vector files.
pub(super) fn assert_vector_parity(filename: &str) {
    let vector = load_vector(filename);

    let kind_str = vector["kind"].as_str().expect("kind must be string");
    let kind = ReviewKind::from_str(kind_str)
        .unwrap_or_else(|| panic!("unknown kind '{}' in vector {}", kind_str, filename));
    let now = vector["now"].as_str().expect("now must be string");
    let drawers = drawers_from_vector(&vector);

    // Generate the session using the Rust engine.
    let got = generate_session(kind, &drawers, now);

    // Normalize the expected session from the vector file.
    let expected_raw = vector["expectedSession"].clone();
    let expected = normalize_json(expected_raw);

    // Serialize both to compact JSON for byte-identical comparison.
    let got_json = serde_json::to_string(&got)
        .expect("failed to serialize generated session");
    let expected_json = serde_json::to_string(&expected)
        .expect("failed to serialize expected session");

    assert_eq!(
        got_json, expected_json,
        "parity failure for vector '{}'\n  GOT:      {}\n  EXPECTED: {}",
        filename, got_json, expected_json,
    );
}
