//! Shared setup for the orchestration tests: branch ids and the id and
//! argument builders.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use uuid::Uuid;

pub(super) const BRANCH: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";
pub(super) const LOSER: &str = "cccccccc-cccc-4ccc-8ccc-cccccccccccc";

pub(super) fn id(value: &str) -> Uuid { Uuid::parse_str(value).unwrap() }
pub(super) fn args(entries: impl IntoIterator<Item = (&'static str, JsonValue)>) -> JsonValue {
    JsonValue::Object(entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect::<BTreeMap<_, _>>())
}
