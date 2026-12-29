use super::*;

impl FactCanonicalValueStore {
    /// Whether `row`'s identity columns (every column `insert` writes besides
    /// the id and the payload) equal `value`'s fields, compared by bytes. A row
    /// whose columns disagree with its payload is skipped by `values` and is
    /// never rewritten by the upgrade or by template-fact re-projection.
    pub fn identity_columns_match(row: &BTreeMap<String, TypedValue>, value: &KGFactCanonicalValue) -> bool {
        row.get("catalog_id") == Some(&TypedValue::Text(value.catalog_id.clone()))
            && row.get("shape_id") == Some(&TypedValue::Text(value.shape_id.clone()))
            && row.get("value_type") == Some(&TypedValue::Text(value.value_type.clone()))
            && row.get("normalized_value") == Some(&TypedValue::Text(value.normalized_value.clone()))
            && row.get("payload_version") == Some(&TypedValue::Int(value.payload_version))
            && match (row.get("temporal_precision"), &value.temporal_precision) {
                (None | Some(TypedValue::Null), None) => true,
                (Some(TypedValue::Text(stored)), Some(precision)) => stored == precision,
                _ => false,
            }
    }

    /// The stored canonical values of `fact_ids`, keyed by the stored id. A
    /// row that is not a canonical value, or whose identity columns disagree
    /// with its payload, is skipped. A row in the earlier Rust encoding that
    /// `mootx01 upgrade` converts (`earlier_rust_payload_value`), with matching
    /// columns, is `Err(LocusKitError::unconverted_canonical_payload())`; any
    /// other earlier-encoding row is skipped, since no upgrade would clear it.
    /// A storage failure is `LocusKitError::Storage`.
    pub fn values(rows: &dyn RowStore, fact_ids: &[String])
        -> Result<BTreeMap<String, KGFactCanonicalValue>, LocusKitError> {
        if fact_ids.is_empty() { return Ok(BTreeMap::new()); }
        let ids = fact_ids.iter().cloned().collect::<std::collections::BTreeSet<_>>();
        let values: Vec<TypedValue> = ids.iter().cloned().map(TypedValue::Text).collect();
        let found = persistence_kit::query_in_chunks(rows, "kg_fact_canonical_values",
            &persistence_kit::Column::new("kg_fact_canonical_values", "fact_id"), &values, None)
            .map_err(LocusKitError::Storage)?;
        let mut result = BTreeMap::new();
        for row in found {
            let Some(TypedValue::Text(id)) = row.get("fact_id") else { continue; };
            // A reopened SQLite connection can expose JSON's physical BLOB
            // before the optional table is registered. Validate both identically.
            let payload = match row.get("canonical_payload") {
                Some(TypedValue::Json(bytes) | TypedValue::Blob(bytes)) => bytes,
                _ => continue,
            };
            if let Some(value) = Self::decode_payload(payload) {
                if Self::identity_columns_match(&row.values, &value) { result.insert(id.clone(), value); }
            } else if Self::earlier_rust_payload_value(payload).is_some_and(|value| Self::identity_columns_match(&row.values, &value)) {
                return Err(LocusKitError::unconverted_canonical_payload());
            }
        }
        Ok(result)
    }
}
