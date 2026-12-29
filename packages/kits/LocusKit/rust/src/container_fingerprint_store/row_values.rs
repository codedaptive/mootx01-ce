use super::*;

/// Every column of one container row.
pub(super) fn row_values(wing: &str, room: &str, fp: ContainerFingerprint, now: i64) -> BTreeMap<String, TypedValue> {
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("wing".to_string(), TypedValue::Text(wing.to_string()));
    values.insert("room".to_string(), TypedValue::Text(room.to_string()));
    values.insert("adjectiveOR".to_string(), TypedValue::Bitmap(fp.adjective));
    values.insert("operationalOR".to_string(), TypedValue::Bitmap(fp.operational));
    values.insert("provenanceOR".to_string(), TypedValue::Bitmap(fp.provenance));
    values.insert("operationalAND".to_string(), TypedValue::Bitmap(fp.operational_and));
    values.insert("updatedAt".to_string(), TypedValue::Timestamp(now));
    values
}
