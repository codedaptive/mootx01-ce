use super::*;

pub(crate) fn drawer_from_row(row: &StorageRow) -> Result<Drawer, LocusKitError> {
    let raw_lineage = string_value_of(row.get("lineageID"));
    let lineage_id = if raw_lineage.is_empty() {
        let id = string_value_of(row.get("id"));
        if id.is_empty() {
            return Err(LocusKitError::CorruptStoredValue {
                table: "drawers".to_string(),
                column: "id".to_string(),
                stored_text: String::new(),
            });
        }
        persistence_kit::row_key_derivation::deterministic_row_key(&id)
    } else {
        persistence_kit::row_key_derivation::parse_uuid_text(&raw_lineage).ok_or_else(|| LocusKitError::CorruptStoredValue {
            table: "drawers".to_string(),
            column: "lineageID".to_string(),
            stored_text: raw_lineage.clone(),
        })?
    };
    let missing_event_time = || LocusKitError::CorruptStoredValue {
        table: "drawers".to_string(),
        column: "eventTime".to_string(),
        stored_text: String::new(),
    };
    Ok(Drawer {
        id: string_value_of(row.get("id")),
        lineage_id,
        content: string_value_of(row.get("content")),
        parent_node_id: string_value_of(row.get("parent_node_id")),
        source_file: opt_string_value_of(row.get("sourceFile")),
        chunk_index: opt_int_value_of(row.get("chunkIndex")),
        added_by: string_value_of(row.get("addedBy")),
        filed_at: stored_date_ms("drawers", "filedAt", row.get("filedAt"))?,
        event_time: match row.get("eventTime") {
            None | Some(TypedValue::Null) => Err(missing_event_time()),
            Some(TypedValue::Text(s)) if s.is_empty() => Err(missing_event_time()),
            value => stored_date_ms("drawers", "eventTime", value),
        }?,
        embedding_model_id: string_value_of(row.get("embeddingModelID")),
        tombstoned_at: opt_stored_date_ms(row.get("tombstonedAt")),
        removed_by_batch: opt_string_value_of(row.get("removedByBatch")),
        provenance: i64_value_of(row.get("provenance")),
        adjective_bitmap: i64_value_of(row.get("adjectiveBitmap")),
        operational_bitmap: i64_value_of(row.get("operationalBitmap")),
        udc_code: string_value_of(row.get("udcCode")),
        udc_facets: opt_string_value_of(row.get("udcFacets")),
        wikidata_qid: opt_string_value_of(row.get("wikidataQID")),
        wikidata_qids_secondary: opt_string_value_of(row.get("wikidataQidsSecondary")),
        ssc_facts: opt_string_value_of(row.get("ssc_facts")),
        subject: opt_string_value_of(row.get("subject")),
        subject_pipeline_version: opt_string_value_of(row.get("subject_pipeline_version")),
        subject_at: opt_stored_date_ms(row.get("subject_at")),
    })
}
