//! `DrawerStoreCore::update_dataset_content`: the dataset-handle content write behind `DrawerStore::update_dataset_content`.
use super::*;

impl DrawerStoreCore {
    /// Overwrite one dataset handle drawer's `content` inside one serializable
    /// source transaction at `now` (Rust twin of Swift's internal
    /// `DrawerStore.updateDatasetContent`). Returns the count of rows updated
    /// (0 = drawer not found).
    pub(super) fn update_dataset_content_core(&self, drawer_id: &str, content: &str, now: i64) -> Result<usize, LocusKitError> {
        let pred = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        // The operationalBitmap is read inside the transaction, so the
        // content-derived bits (cookbook §2.4.1) are cleared in the same UPDATE
        // as the content-derived columns (§4 invariant), and a bit a peer set
        // between the read and the write (bit 31 `EVER_ACCEPTED`) is never
        // dropped (LOCUSKIT_SPEC § operationalBitmap bit 31, Every writer reads
        // inside its transaction).
        let mut count = 0usize;
        self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rows = txn.row_store();
            count = 0;
            let candidates = rows.query(T_DRAWERS, Some(&pred), &[], None, None)?;
            let Some(row) = preferred_row(&candidates, "id", drawer_id) else { return Ok(()) };
            let pred = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
            let cleared_op = i64_value_of(row.get("operationalBitmap"))
                & !DrawerFeatureFlags::CLEARED_ON_CONTENT_WRITE;
            let mut values = BTreeMap::new();
            values.insert("content".to_string(), TypedValue::Text(content.to_string()));
            values.insert("operationalBitmap".to_string(), TypedValue::Bitmap(cleared_op));
            // The content-derived columns (ssc_facts, subject trio) describe the
            // old content; NULL-on-edit in the same statement is the
            // regeneration trigger.
            insert_cleared_representation(&mut values);
            count = rows.update(T_DRAWERS, values, &pred)?;
            Ok(())
        }).map_err(LocusKitError::Storage)?;
        Ok(count)
    }
}
