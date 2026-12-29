// codechi:test rit
use super::PersistedAuthorization;
use serde_json::json;
use uuid::Uuid;

fn authorization(renewal_reason: Option<&str>) -> PersistedAuthorization {
    PersistedAuthorization {
        bookmark_data: "ZmlsZTovLy92YXVsdA==".into(),
        display_name: "Notes".into(),
        estate_id: Uuid::parse_str("12345678-1234-5678-90ab-1234567890ab").unwrap(),
        needs_renewal: renewal_reason.is_some(),
        renewal_reason: renewal_reason.map(Into::into),
        vault_url: "file:///vault".into(),
    }
}

#[test]
fn writes_swift_keys_with_uppercase_estate_and_no_absent_reason() {
    assert_eq!(serde_json::to_value(authorization(None)).unwrap(), json!({
        "bookmarkData": "ZmlsZTovLy92YXVsdA==", "displayName": "Notes",
        "estateID": "12345678-1234-5678-90AB-1234567890AB", "needsRenewal": false, "vaultURL": "file:///vault"
    }));
    assert_eq!(serde_json::to_value(authorization(Some("vault-access-revoked"))).unwrap()["renewalReason"], "vault-access-revoked");
}

#[test]
fn reads_estate_in_either_case_and_reason_absent_or_null() {
    for estate in ["12345678-1234-5678-90ab-1234567890ab", "12345678-1234-5678-90AB-1234567890AB"] {
        let mut file = json!({"bookmarkData":"ZmlsZTovLy92YXVsdA==", "displayName":"Notes", "estateID":estate,
                              "needsRenewal":false, "vaultURL":"file:///vault"});
        assert_eq!(serde_json::from_value::<PersistedAuthorization>(file.clone()).unwrap(), authorization(None));
        file["renewalReason"] = json!(null);
        assert_eq!(serde_json::from_value::<PersistedAuthorization>(file).unwrap(), authorization(None));
    }
}

#[test]
fn unhyphenated_or_invalid_estate_makes_the_file_unreadable() {
    for estate in ["123456781234567890ab1234567890ab", "{12345678-1234-5678-90ab-1234567890ab}", "not-a-uuid"] {
        let file = json!({"bookmarkData":"", "displayName":"Notes", "estateID":estate, "needsRenewal":false, "vaultURL":"file:///vault"});
        assert!(serde_json::from_value::<PersistedAuthorization>(file).is_err(), "{estate}");
    }
}

#[test]
fn a_missing_required_key_makes_the_file_unreadable() {
    let file = json!({"bookmarkData":"", "displayName":"Notes", "estateID":"12345678-1234-5678-90ab-1234567890ab", "vaultURL":"file:///vault"});
    assert!(serde_json::from_value::<PersistedAuthorization>(file).is_err());
}
