// codechi:test rit
// exclusion_reason_tests.rs: the shared exclusion-reason fixture parses and writes back as it states.

use super::*;
use crate::derivations::SourceByteRange;

/// Every case of the shared fixture parses as it states.
#[test]
fn exclusion_reason_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../Tests/Fixtures/adr032033/P14-exclusion-reasons.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert!(cases.len() >= 20);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let reason = case["reason"].as_str().unwrap();
        assert_eq!(parse(reason), expected(&case["expected"]), "{name}");
        // A parsed v2 reason is written back byte for byte.
        if let (Some(QualifiedReason::Exclusions(clauses)), true) = (parse(reason), reason.starts_with(EXCLUSIONS_V2)) {
            assert_eq!(format_exclusions(&clauses), reason, "{name}");
        }
    }
}

fn expected(value: &serde_json::Value) -> Option<QualifiedReason> {
    if value.is_null() { return None; }
    let clauses = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|clause| ExclusionClause {
        digest: clause["digest"].as_str().unwrap().into(),
        scope: clause["ranges"].as_array().map(|ranges| ranges.iter()
            .map(|r| SourceByteRange::new(r[0].as_i64().unwrap(), r[1].as_i64().unwrap())).collect()),
        shapes: clause["shapes"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().into()).collect(),
    }).collect::<Vec<_>>();
    if let Some(found) = value.get("exclusions") { return Some(QualifiedReason::Exclusions(clauses(found))); }
    let routing = &value["routing"];
    Some(QualifiedReason::Routing {
        exclusions: (!routing["exclusions"].is_null()).then(|| clauses(&routing["exclusions"])),
        selections: serde_json::from_value(routing["selections"].clone()).unwrap(),
    })
}
