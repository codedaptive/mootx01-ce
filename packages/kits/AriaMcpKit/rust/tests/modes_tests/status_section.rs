// codechi:test zit
//! Byte identity of `modes_status_section()` against its shared fixture (J).

use std::fs;
use std::path::Path;

// MARK: - J. Byte-identity: modesStatusSection surface (shared fixture)

/// Gate: `modes_status_section()` must produce the byte-identical string
/// pinned in a shared conformance fixture (JSON) that both ports read. If either
/// port's rendering diverges (different separator, missing mode, wrong contract
/// text), this test catches it.
///
/// How it fails if reverted: changing the `status_line()` format string or
/// the mode contract text without updating the fixture → assert fires;
/// also fails if the Rust output diverges from the fixture, surfacing a parity break.
#[test]
fn modes_status_section_byte_identity() {
    use aria_mcp::session_protocol::modes_status_section;

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    let fixture_path = Path::new(&manifest_dir)
        .parent()
        .unwrap()
        .join("Tests/Conformance/modes_status_section_fixture.json");

    let data = fs::read_to_string(&fixture_path)
        .unwrap_or_else(|e| panic!("Failed to read modes_status_section fixture at {}: {}", fixture_path.display(), e));

    let parsed: serde_json::Value = serde_json::from_str(&data)
        .expect("Modes status section fixture JSON must be valid");

    let expected = parsed.get("expected")
        .and_then(|v| v.as_str())
        .expect("Fixture must have 'expected' string field");

    let actual = modes_status_section();

    assert_eq!(
        actual, expected,
        "modes_status_section() must be byte-identical to fixture.\nExpected:\n{}\n\nActual:\n{}",
        expected, actual
    );
}
