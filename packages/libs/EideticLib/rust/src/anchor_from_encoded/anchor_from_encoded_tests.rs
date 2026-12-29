// codechi:test zut
use super::*;

// ── lookup — anchor mapping ──────────────────────────────────────────

#[test]
fn anchor_from_encoded_passes_code_and_qid_through() {
    for (code, qid, expected_code, expected_qid, confidence) in [
        (Some("540"), Some("Q2329"), "540", Some("Q2329"), 32),
        (Some("540"), None, "540", None, 32),
        (Some("000"), None, "000", None, 32),
        (None, Some("Q2329"), "", None, 0),
    ] {
        let anchor = anchor_from_encoded(
            (code.map(str::to_owned), qid.map(str::to_owned)),
            "fixture-1.2.3",
        );
        assert_eq!(anchor.code, expected_code);
        assert_eq!(anchor.wikidata_qid.as_deref(), expected_qid);
        assert_eq!(anchor.confidence, confidence);
        assert_eq!(anchor.data_version, "fixture-1.2.3");
    }
}

#[test]
fn lookup_carries_medium_confidence_for_resolved_code() {
    // Checks the mapping every lookup uses: resolved codes carry medium
    // confidence (32), independently of the encoder's code selection.
    let anchor = anchor_from_encoded(
        (Some("570".to_string()), Some("Q420".to_string())),
        "fixture",
    );
    assert_eq!(
        anchor.confidence, 32,
        "resolved code must carry medium confidence (32)"
    );
}

#[test]
fn lookup_empty_string_yields_empty_anchor() {
    // Checks the mapping without loading FDC; the empty_input vector
    // checks the resulting empty code through the public lookup.
    let anchor = anchor_from_encoded((None, None), "fixture");
    assert_eq!(anchor.code, "");
    assert_eq!(anchor.confidence, 0);
    assert!(anchor.wikidata_qid.is_none());
}

#[test]
fn lookup_carries_data_version() {
    // Checks the mapping every lookup uses on both branches. Production
    // passes Fdc::data_version(); all_vectors_match_code checks that real
    // lookups carry it.
    for encoded in [
        (Some("540".to_string()), Some("Q2329".to_string())),
        (None, None),
    ] {
        let anchor = anchor_from_encoded(encoded, "fixture-1.2.3");
        assert!(!anchor.data_version.is_empty());
        assert_eq!(anchor.data_version, "fixture-1.2.3");
    }
}
