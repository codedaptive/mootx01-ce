//! Shared setup for the lens live tests: the `args!` argument-map macro and
//! the public-door filing helper.

use std::collections::BTreeMap;

use crate::test_support;

use serving_lib::JsonValue;
use test_support::SelectedV2Session;

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $key:expr => $value:expr ),+ $(,)? ) => {{
        let mut values = BTreeMap::new();
        $( values.insert($key.to_owned(), JsonValue::try_from(serde_json::json!($value)).unwrap()); )+
        values
    }};
}

pub(super) fn file(session: &SelectedV2Session, content: &str) -> String {
    let filed = session
        .call(
            "moot_file_memory",
            &args![
                "content" => content,
                "subject" => content,
                "location" => "lens-live-room",
            ],
        )
        .expect("selected-v2 file_memory must dispatch");
    assert_eq!(filed["isError"], serde_json::json!(false), "{filed:?}");
    filed["structuredContent"]["data"]["memory_id"]
        .as_str()
        .expect("file receipt must expose memory_id")
        .to_owned()
}
