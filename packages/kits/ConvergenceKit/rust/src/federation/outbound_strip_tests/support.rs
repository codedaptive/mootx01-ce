//! Setup for `outbound_strip_tests`: the update change the tests strip.

use super::*;

pub(super) fn update(changed: Option<&[&str]>) -> TableChange {
    TableChange { table: "derivation_results".into(), event: StorageEvent::Update, row_key: None,
        values: Some(BTreeMap::from([("id".to_string(), TypedValue::Text("r".into())),
            ("outcome".to_string(), TypedValue::Text("partial".into())),
            ("quality_rank".to_string(), TypedValue::Int(5))])),
        hlc: None, origin: ChangeOrigin::Local,
        changed_columns: changed.map(|columns| columns.iter().map(|c| c.to_string()).collect()) }
}
