use super::*;

pub fn run(
    storage: &dyn Storage,
    build_projection: &dyn Fn(&str, &str, &str) -> String,
    projection_version: &str,
) -> Result<KGFactSearchProjectionBackfillReport, LocusKitError> {
    open_current(storage, false)?;
    let rows = storage.row_store();

    let fact_rows = rows
        .query("kg_facts", None, &[], None, None)
        .map_err(LocusKitError::Storage)?;

    let mut report = KGFactSearchProjectionBackfillReport::default();
    for row in &fact_rows {
        if text_value(row, "searchProjectionVersion") == projection_version {
            continue;
        }
        report.scanned += 1;

        let subject   = text_value(row, "subject");
        let predicate = text_value(row, "predicate");
        let object    = text_value(row, "object");
        let fact_id   = text_value(row, "id");

        let projection = build_projection(&subject, &predicate, &object);

        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("searchProjection".to_string(), TypedValue::Text(projection));
        values.insert(
            "searchProjectionVersion".to_string(),
            TypedValue::Text(projection_version.to_string()),
        );
        rows.update("kg_facts", values, &fact_id_predicate(&fact_id))
            .map_err(LocusKitError::Storage)?;
        report.updated += 1;
    }
    Ok(report)
}

fn fact_id_predicate(fact_id: &str) -> StoragePredicate {
    StoragePredicate::Eq(
        Column::new("kg_facts", "id"),
        TypedValue::Text(fact_id.to_string()),
    )
}

fn text_value(row: &StorageRow, name: &str) -> String {
    match row.get(name) {
        Some(TypedValue::Text(s)) => s.clone(),
        Some(TypedValue::Uuid(u)) => crate::drawer_fingerprint::uuid_text(u),
        _ => String::new(),
    }
}
