use super::*;

impl FactCanonicalValueStore {
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new("LocusKitCanonicalFactValues", 1, vec![
            persistence_kit::TableDeclaration::new("kg_fact_canonical_values", vec![
                ColumnDeclaration::new("fact_id", ColumnType::Text),
                ColumnDeclaration::new("catalog_id", ColumnType::Text),
                ColumnDeclaration::new("shape_id", ColumnType::Text),
                ColumnDeclaration::new("value_type", ColumnType::Text),
                ColumnDeclaration::new("normalized_value", ColumnType::Text),
                ColumnDeclaration::new("temporal_precision", ColumnType::Text).nullable(),
                ColumnDeclaration::new("payload_version", ColumnType::Int),
                ColumnDeclaration::new("canonical_payload", ColumnType::Json),
            ], vec!["fact_id".into()])
        ]).with_indices(vec![IndexDeclaration::new(
            "idx_kg_fact_canonical_catalog_shape", "kg_fact_canonical_values",
            vec!["catalog_id".into(), "shape_id".into()]
        )])
    }

    /// The publication callback invokes this after acceptance and before the
    /// enclosing serializable transaction commits.
    pub fn insert(rows: &dyn RowStore, fact_id: &str, value: &KGFactCanonicalValue)
        -> Result<(), StorageError> {
        if fact_id.is_empty() || value.payload_version <= 0 || value.catalog_id.is_empty()
            || value.shape_id.is_empty() || value.predicate_id.is_empty() {
            return Err(StorageError::BackendError { underlying: "canonical fact identity is incomplete".into() });
        }
        let payload = Self::encoded_payload(value).map_err(|e| StorageError::BackendError { underlying: e.to_string() })?;
        let values = BTreeMap::from([
            ("fact_id".into(), TypedValue::Text(fact_id.into())),
            ("catalog_id".into(), TypedValue::Text(value.catalog_id.clone())),
            ("shape_id".into(), TypedValue::Text(value.shape_id.clone())),
            ("value_type".into(), TypedValue::Text(value.value_type.clone())),
            ("normalized_value".into(), TypedValue::Text(value.normalized_value.clone())),
            ("temporal_precision".into(), value.temporal_precision.clone().map(TypedValue::Text).unwrap_or(TypedValue::Null)),
            ("payload_version".into(), TypedValue::Int(value.payload_version)),
            ("canonical_payload".into(), TypedValue::Json(payload)),
        ]);
        rows.upsert("kg_fact_canonical_values", values, &["fact_id".into()]).map(|_| ())
    }
}
