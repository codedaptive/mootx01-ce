use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use super::pairs::PAIRS;

pub fn rows() -> Vec<BTreeMap<String, TypedValue>> {
    PAIRS
        .iter()
        .map(|(id, label)| {
            BTreeMap::from([
                ("id".to_owned(), TypedValue::Text((*id).to_owned())),
                ("label".to_owned(), TypedValue::Text((*label).to_owned())),
            ])
        })
        .collect()
}
