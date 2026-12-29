use std::collections::BTreeMap;

use serving_lib::JsonValue;

pub(super) type Object = BTreeMap<String, JsonValue>;
