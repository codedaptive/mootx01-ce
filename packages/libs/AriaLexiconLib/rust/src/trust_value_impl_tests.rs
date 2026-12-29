// codechi:test zit
use super::*;

#[test]
fn trust_value_count_is_seven() {
    assert_eq!(TrustValue::ALL.len(), 7);
}

#[test]
fn trust_value_declaration_order() {
    assert_eq!(TrustValue::ALL, [
        TrustValue::Verbatim,
        TrustValue::Observed,
        TrustValue::Imported,
        TrustValue::Canonical,
        TrustValue::Derived,
        TrustValue::Proposed,
        TrustValue::Ambient,
    ]);
}

#[test]
fn trust_value_bitmap_raws_match_locuskit() {
    let cases: [(TrustValue, i64); 7] = [
        (TrustValue::Verbatim, 0),
        (TrustValue::Observed, 1),
        (TrustValue::Imported, 2),
        (TrustValue::Canonical, 3),
        (TrustValue::Derived, 4),
        (TrustValue::Proposed, 5),
        (TrustValue::Ambient, 6),
    ];
    assert_eq!(cases.map(|(trust, _)| trust), TrustValue::ALL);
    for (trust, raw) in cases {
        assert_eq!(trust.bitmap_raw(), raw);
    }
    assert_eq!(TrustValue::Ambient.bitmap_raw(), 6);
}
