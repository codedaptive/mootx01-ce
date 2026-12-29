// codechi:test zit
// Tests fail-closed sensitivity decoding from provenance words.
use crate::provenance::Sensitivity;

#[test]
fn sensitivity_from_provenance_fail_closed_table() {
    let cases = [
        (3 | (2i64 << 18) | (16i64 << 24) | (0i64 << 30) | (1i64 << 36), Sensitivity::Normal),
        (3 | (2i64 << 18) | (16i64 << 24) | (16i64 << 30) | (1i64 << 36), Sensitivity::Elevated),
        (3 | (2i64 << 18) | (16i64 << 24) | (32i64 << 30) | (1i64 << 36), Sensitivity::Restricted),
        (3 | (2i64 << 18) | (16i64 << 24) | (48i64 << 30) | (1i64 << 36), Sensitivity::Secret),
        (3 | (2i64 << 18) | (16i64 << 24) | (8i64 << 30) | (1i64 << 36), Sensitivity::Secret),
        (((1i64 << 30) - 1) | (!0i64 << 36), Sensitivity::Normal),
        (i64::MIN | (16i64 << 30), Sensitivity::Elevated),
    ];
    let mismatches: Vec<_> = cases.into_iter().filter_map(|(word, expected)| {
        let actual = Sensitivity::from_provenance_fail_closed(word);
        (actual != expected).then(|| format!("word {word}: expected {expected:?}, got {actual:?}"))
    }).collect();
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
