use super::*;

pub(super) fn recall_rating_values(
    rating: &crate::recall_rating::RecallRating,
) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("drawer_id".to_string(), TypedValue::Text(rating.drawer_id.clone()));
    m.insert("rating".to_string(), TypedValue::Float(rating.rating));
    m.insert("contests".to_string(), TypedValue::Int(rating.contests));
    // updated_at is stored as TEXT ISO8601 per the fleet rule; the struct
    // already carries the string, so no conversion happens here.
    m.insert("updated_at".to_string(), TypedValue::Text(rating.updated_at.clone()));
    m
}

pub(super) fn recall_rating_from_row(row: &StorageRow) -> crate::recall_rating::RecallRating {
    crate::recall_rating::RecallRating {
        drawer_id: string_value_of(row.get("drawer_id")),
        rating: opt_float_value_of(row.get("rating")).unwrap_or(0.0),
        contests: i64_value_of(row.get("contests")),
        updated_at: recalled_at_string(row.get("updated_at")),
    }
}
