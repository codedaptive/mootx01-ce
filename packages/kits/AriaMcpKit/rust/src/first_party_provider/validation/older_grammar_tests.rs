// codechi:test rit
use serde_json::json;
use super::older_grammar::check_older_grammar;

#[test]
fn review_state_filter_requires_contract_1_3() {
    let properties = json!({"filter":{"type":"string"}});
    let arguments = json!({"filter":"accepted"});
    assert!(check_older_grammar("moot_fact_search", properties.as_object().unwrap(), arguments.as_object().unwrap(), "1.2.0").is_err());
    assert!(check_older_grammar("moot_fact_search", properties.as_object().unwrap(), arguments.as_object().unwrap(), "1.3.0").is_ok());
}
