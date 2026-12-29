// codechi:test zut
use super::*;
use serde_json::json;

fn entry_json() -> serde_json::Value {
    json!({"recordID":"rec-a", "destinationID":"personal/capture", "sensitivity":"normal", "exportEligible":true, "lanEligible":false})
}

#[test]
fn decodes_all_five_fields() {
    let entry: LanLedgerEntry = serde_json::from_value(entry_json()).unwrap();
    assert_eq!(entry.record_id, "rec-a");
    assert_eq!(entry.destination_id, "personal/capture");
    assert_eq!(entry.sensitivity, "normal");
    assert!(entry.export_eligible);
    assert!(!entry.lan_eligible);
}

#[test]
fn every_field_is_required() {
    for key in ["recordID", "destinationID", "sensitivity", "exportEligible", "lanEligible"] {
        let mut value = entry_json();
        value.as_object_mut().unwrap().remove(key);
        assert!(serde_json::from_value::<LanLedgerEntry>(value).is_err(), "missing {key}");
    }
}

#[test]
fn every_field_rejects_wrong_type() {
    for (key, wrong) in [("recordID", json!(false)), ("destinationID", json!(false)), ("sensitivity", json!(false)), ("exportEligible", json!("true")), ("lanEligible", json!("true"))] {
        let mut value = entry_json();
        value[key] = wrong;
        assert!(serde_json::from_value::<LanLedgerEntry>(value).is_err(), "wrong type for {key}");
    }
}

#[test]
fn extra_fields_are_ignored() {
    let mut value = entry_json();
    value["futureField"] = json!({"nested": 1});
    let entry: LanLedgerEntry = serde_json::from_value(value).unwrap();
    assert_eq!(entry.record_id, "rec-a");
    assert_eq!(entry.destination_id, "personal/capture");
    assert_eq!(entry.sensitivity, "normal");
    assert!(entry.export_eligible);
    assert!(!entry.lan_eligible);
}
