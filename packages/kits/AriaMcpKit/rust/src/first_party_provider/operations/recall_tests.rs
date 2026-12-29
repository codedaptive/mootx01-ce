// codechi:test zit
use serde_json::Map;
use super::{recall::run, super::call_test_support::with_call};

#[test]
fn unsupported_recall_name_is_method_not_found() {
    with_call("moot_dream", |call| {
        assert_eq!(run(call, Map::new()), Err("Method not found: moot_dream".to_owned()));
    });
}
