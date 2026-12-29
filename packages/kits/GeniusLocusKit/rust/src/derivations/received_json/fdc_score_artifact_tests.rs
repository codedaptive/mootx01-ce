// codechi:test rit
//! The shared `fdc-score.v2` artifact decodes and re-encodes to its fixture bytes.

use super::*;
use crate::derivations::DerivationIdentity;
use lattice_lib::lattice_scoring::LatticeScoreResult;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../Tests/Fixtures/adr032033/P10-fdc-score-artifact.json")).unwrap()
}

#[test]
fn the_shared_fdc_score_artifact_round_trips() {
    let f = fixture();
    let bytes = f["artifact"].as_str().unwrap().as_bytes();
    let score: LatticeScoreResult = from_slice(bytes).unwrap();
    let expected: LatticeScoreResult = serde_json::from_value(f["expected"].clone()).unwrap();
    assert_eq!(score, expected);
    assert_eq!(score.package_id, "gliclass-fdc@1");
    assert_eq!(score.coverage.covered_label_ids, ["label-004", "label-005"]);
    assert_eq!(DerivationIdentity::canonical_data_swift_numbers(&score).unwrap(), bytes);
    // serde_json's own form is not the shared one; `canonical_data_swift_numbers`
    // writes the shared form.
    assert_ne!(DerivationIdentity::canonical_data(&score).unwrap(), bytes);
}

/// Every edge value of the shared number fixture: the encoder writes the
/// fixture's text for it, and the bytes decode back to the same bits.
#[test]
fn the_fdc_score_number_form_matches_the_shared_fixture() {
    use lattice_lib::lattice_scoring::{LatticeScore, LatticeScoreKind};
    let f: serde_json::Value = serde_json::from_str(include_str!("../../../../Tests/Fixtures/adr032033/P10-fdc-score-numbers.json")).unwrap();
    let cases = f["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 27);
    let mut serde_differs = 0;
    for case in cases {
        let value = f64::from_bits(u64::from_str_radix(case["bits"].as_str().unwrap(), 16).unwrap());
        let text = case["text"].as_str().unwrap();
        let expected = format!("{{\"code\":\"fdc:001\",\"rawScore\":{text},\"scoreKind\":\"sigmoid\"}}");
        let score = LatticeScore::new("fdc:001", value, LatticeScoreKind::Sigmoid);
        assert_eq!(String::from_utf8(DerivationIdentity::canonical_data_swift_numbers(&score).unwrap()).unwrap(), expected, "{text}");
        let decoded: LatticeScore = serde_json::from_str(&expected).unwrap();
        assert_eq!(decoded.raw_score.to_bits(), value.to_bits(), "{text}");
        if DerivationIdentity::canonical_data(&score).unwrap() != expected.as_bytes() { serde_differs += 1; }
    }
    // serde_json's own form differs on 12 of the 27 (`1.0` and `0.00001` among them).
    assert_eq!(serde_differs, 12);
    // Not finite: serde_json writes `null`, as `canonical_data` does. The
    // writer only encodes scores `valid_score` found finite, and a `null`
    // score is refused at its number position on receipt.
    assert!(String::from_utf8(DerivationIdentity::canonical_data_swift_numbers(
        &LatticeScore::new("fdc:001", f64::NAN, LatticeScoreKind::Sigmoid)).unwrap()).unwrap().contains("\"rawScore\":null"));
}

/// The camelCase `Id` spellings (`packageId`, `providerRecipeId`, `catalogId`,
/// `policyProfileId`, `coveredLabelIds`) do not decode: an artifact stored in
/// them is not read as a score.
#[test]
fn the_pre_2s21g_fdc_score_spelling_does_not_decode() {
    let mut text = fixture()["artifact"].as_str().unwrap().to_owned();
    for (new, old) in [("packageID", "packageId"), ("providerRecipeID", "providerRecipeId"), ("catalogID", "catalogId"),
        ("policyProfileID", "policyProfileId"), ("coveredLabelIDs", "coveredLabelIds")] {
        assert_eq!(text.matches(&format!("\"{new}\"")).count(), 1, "{new}");
        text = text.replace(&format!("\"{new}\""), &format!("\"{old}\""));
    }
    assert!(from_slice::<LatticeScoreResult>(text.as_bytes()).is_err());
}
