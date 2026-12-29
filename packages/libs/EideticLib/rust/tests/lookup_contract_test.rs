// codechi:test rit
// lookup_contract_test.rs: end-to-end tests for EideticLib's public lookup
// contract against LatticeLib's bundled FDC artifacts.

use eidetic_lib::{lookup, lookup_no_record_with_kind};
use lattice_lib::FdcContentKind;

// ── lookup — behavioral contract ─────────────────────────────────────
//
// Determinism and content-kind routing are checked here. Vector-based
// exact-code conformance is in rust/tests/lookup_conformance_test.rs;
// anchor and confidence values are checked on the mapping in src/anchor_from_encoded.rs.

// slow: end-to-end product validation (FDC build)
#[test]
fn lookup_is_deterministic() {
    let _guard = crate::serial::global_lock();
    let a = lookup("philosophy");
    let b = lookup("philosophy");
    assert_eq!(a, b);
}

// ── lookup — content kind ────────────────────────────────────────────

// slow: end-to-end product validation (FDC build)
#[test]
fn content_kind_lookup_anchors_code_and_text() {
    let _guard = crate::serial::global_lock();
    let text = "Biology is the scientific study of life and living organisms.";
    assert_eq!(
        lookup_no_record_with_kind("let x = 1", FdcContentKind::Code).code,
        "005",
        "code content anchors at 005"
    );
    assert_eq!(
        lookup_no_record_with_kind(text, FdcContentKind::Text),
        lookup(text),
        "text content takes the base lookup path"
    );
    assert_eq!(
        lookup_no_record_with_kind("", FdcContentKind::Code).code,
        "",
        "empty input stays the empty anchor"
    );
}
