// codechi:test rit
use serde_json::json;
use super::admitted_contract_version::admitted_contract_version;

#[test]
fn admitted_tuple_requires_exact_keys_and_matching_digest() {
    let tuple = json!({"contract_version":"1.2.0", "aria_supported_version":"v2", "capability_digest":"7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06"});
    assert_eq!(admitted_contract_version(tuple.as_object().unwrap()), Some("1.2.0"));
    let mut extra = tuple.as_object().unwrap().clone();
    extra.insert("extra".into(), json!(true));
    assert_eq!(admitted_contract_version(&extra), None);
    let mut mismatched = tuple.as_object().unwrap().clone();
    mismatched.insert("contract_version".into(), json!("1.3.0"));
    assert_eq!(admitted_contract_version(&mismatched), None);
}
