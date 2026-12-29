use super::*;

pub(crate) fn run(
    rows: &dyn RowStore,
    resolver: &dyn KGFactForeignKeyResolver,
) -> StorageResult<KGFactIdentityBackfillReport> {
    let drawer_rows = rows
        .query("drawers", None, &[], None, None)?;
    let mut drawer_candidates: HashMap<String, Vec<StorageRow>> = HashMap::new();
    let mut lineage_set: HashSet<Uuid> = HashSet::new();
    for row in drawer_rows {
        let id = locus_kit::id_binding::storage_id_text(row.get("id")).unwrap_or_default();
        if let Ok(lineage) = Uuid::parse_str(&text_value(&row, "lineageID")) {
            lineage_set.insert(lineage);
        }
        if !id.is_empty() {
            drawer_candidates.entry(locus_kit::id_binding::id_key(&id)).or_default().push(row);
        }
    }

    let fact_rows = rows
        .query("kg_facts", None, &[], None, None)?;

    let temporal_subjects: HashSet<String> = fact_rows
        .iter()
        .filter(|r| text_value(r, "predicate").starts_with("temporal:"))
        .map(|r| text_value(r, "subject"))
        .collect();

    let mut report = KGFactIdentityBackfillReport::default();
    for row in &fact_rows {
        let value = locus_kit::id_binding::storage_id_text(row.get("sourceDrawerID")).unwrap_or_default();
        if value.is_empty() {
            continue;
        }
        report.scanned += 1;

        let source = drawer_candidates.get(&locus_kit::id_binding::id_key(&value))
            .and_then(|candidates| locus_kit::id_binding::preferred_row(candidates, "id", &value));
        let is_local_drawer = source.is_some();
        let is_host_identity = KNOWN_HOST_IDENTITIES.contains(&value.as_str());
        let is_foreign_key = lineage_set.contains(&resolver.lineage_id(&value));
        let is_triple_id = temporal_subjects.contains(&value);
        let matches = [is_local_drawer, is_host_identity, is_foreign_key, is_triple_id]
            .iter()
            .filter(|m| **m)
            .count();
        if matches != 1 {
            report.unclassified += 1;
            continue;
        }

        let fact_id = text_value(row, "id");
        if let Some(source) = source {
            report.local_drawer_ids += 1;
            let drawer_adj = bitmap_value(source, "adjectiveBitmap");
            let drawer_prov = bitmap_value(source, "provenance");
            let fact_adj = bitmap_value(row, "adjectiveBitmap");
            let fact_prov = bitmap_value(row, "provenanceBitmap");
            if fact_adj == 0 && fact_prov == 0 && (drawer_adj != 0 || drawer_prov != 0) {
                let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
                values.insert("adjectiveBitmap".to_string(), TypedValue::Bitmap(drawer_adj));
                values.insert("provenanceBitmap".to_string(), TypedValue::Bitmap(drawer_prov));
                rows.update("kg_facts", values, &fact_id_predicate(&fact_id))?;
                report.inheritance_applied += 1;
            }
            continue;
        }

        let target_column = if is_host_identity {
            if !text_value(row, "addedBy").is_empty() {
                report.unclassified += 1;
                continue;
            }
            report.host_identities += 1;
            "addedBy"
        } else if is_foreign_key {
            if !text_value(row, "foreignSourceKey").is_empty() {
                report.unclassified += 1;
                continue;
            }
            report.foreign_palace_keys += 1;
            "foreignSourceKey"
        } else {
            if !text_value(row, "foreignRecordID").is_empty() {
                report.unclassified += 1;
                continue;
            }
            report.triple_ids += 1;
            "foreignRecordID"
        };
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert(target_column.to_string(), TypedValue::Text(value.clone()));
        values.insert("sourceDrawerID".to_string(), TypedValue::Text(String::new()));
        rows.update("kg_facts", values, &fact_id_predicate(&fact_id))?;
    }
    Ok(report)
}
