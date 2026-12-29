// codechi:test rit
use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::V2DreamRequest;

#[test]
fn request_rejects_unknown_or_malformed_estate_selectors() {
    let unknown = JsonValue::Object(BTreeMap::from([("estateID".to_owned(), JsonValue::String("x".to_owned()))]));
    assert!(V2DreamRequest::decode(&unknown).is_err());
    let malformed = JsonValue::Object(BTreeMap::from([("estate_id".to_owned(), JsonValue::String("x".to_owned()))]));
    assert!(V2DreamRequest::decode(&malformed).is_err());
}
