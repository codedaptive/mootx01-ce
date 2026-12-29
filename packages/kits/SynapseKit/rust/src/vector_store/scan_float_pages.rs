//! `VectorStore`: paging through float rows into a top-K.

use super::*;

impl VectorStore {
    /// One pass of the float table scan under a fixed `generation`: page
    /// through the model's float rows in `item_id` order and rank them.
    ///
    /// Only `item_id`, `vector_index` and `payload` are read. `(item_id,
    /// vector_index)` is unique within one model and generation (the table's
    /// UNIQUE constraint), so those two decide every tie the engine order
    /// leaves, and the model id and version carried by a full record key add
    /// nothing. `dim` is not read: it is NOT NULL and the store writes it from
    /// the payload, so the payload's length is the dimension.
    pub(super) fn scan_float_pages(
        &self,
        probe: &[f32],
        model_id: &str,
        generation: i64,
        k: usize,
        nearest: bool,
        metric: FloatMetric,
        accepting_item_id: Option<&dyn Fn(&str) -> bool>,
    ) -> Result<Vec<(f32, String)>, SynapseKitError> {
        let mut top = FloatScanTopK::new(k, nearest);
        if k == 0 {
            return Ok(Vec::new());
        }
        let page_rows = self.float_scan_page_rows_for(probe.len());
        let item_id_column = Column::new("vectors", "item_id");
        let by_item = [OrderClause::ascending(item_id_column.clone())];
        // The model's serving-generation float rows. Serving-generation
        // filter: shadow rows (generation ≠ serving) are excluded.
        let model_rows = |extra: Option<StoragePredicate>| {
            let mut all = vec![
                StoragePredicate::Eq(
                    Column::new("vectors", "kind"),
                    TypedValue::Int(VectorKind::Float32.raw()),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "model_id"),
                    TypedValue::Text(model_id.to_string()),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "generation"),
                    TypedValue::Int(generation),
                ),
            ];
            all.extend(extra);
            StoragePredicate::all(all)
        };
        let fetch = |predicate: &StoragePredicate, limit: Option<usize>, order: &[OrderClause]| {
            self.storage
                .row_store()
                .query_projected(
                    "vectors",
                    &FLOAT_SCAN_COLUMNS,
                    Some(predicate),
                    order,
                    limit,
                    None,
                )
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))
        };

        // Where the next page starts: `item_id >= resume` (an item cut by the
        // previous page) or `item_id > resume` (an item already read whole).
        let mut resume: Option<(String, bool)> = None;
        loop {
            let after = resume.as_ref().map(|(item, inclusive)| {
                let bound = TypedValue::Text(item.clone());
                if *inclusive {
                    StoragePredicate::Gte(item_id_column.clone(), bound)
                } else {
                    StoragePredicate::Gt(item_id_column.clone(), bound)
                }
            });
            let rows = fetch(&model_rows(after), Some(page_rows), &by_item)?;
            let item_ids: Vec<&str> = rows
                .iter()
                .map(|row| match row.get("item_id") {
                    Some(TypedValue::Text(id)) => id.as_str(),
                    _ => "",
                })
                .collect();
            let plan = plan_page(&item_ids, page_rows);
            for row in &rows[..plan.complete_rows] {
                Self::offer_float_row(&mut top, row, probe, metric, accepting_item_id);
            }
            match plan.end {
                PageEnd::Done => break,
                PageEnd::ResumeAtItem => {
                    resume = Some((item_ids[plan.complete_rows].to_string(), true));
                }
                PageEnd::ReadItemWhole => {
                    // One item fills a page: read all of its rows in one
                    // unpaged query (the peak grows by this one item only),
                    // then continue after it.
                    let item = item_ids[0].to_string();
                    let whole = fetch(
                        &model_rows(Some(StoragePredicate::Eq(
                            item_id_column.clone(),
                            TypedValue::Text(item.clone()),
                        ))),
                        None,
                        &[],
                    )?;
                    for row in &whole {
                        Self::offer_float_row(&mut top, row, probe, metric, accepting_item_id);
                    }
                    resume = Some((item, false));
                }
            }
        }
        Ok(top.into_matches())
    }

    /// Score one projected row (`item_id`, `vector_index`, `payload`) and
    /// offer it to `top`. A row with a missing column, an out-of-range vector
    /// index, or a payload whose dimension is not the probe's is skipped, as
    /// is a row of an item the accepting filter rejects.
    pub(super) fn offer_float_row(
        top: &mut FloatScanTopK,
        row: &StorageRow,
        probe: &[f32],
        metric: FloatMetric,
        accepting_item_id: Option<&dyn Fn(&str) -> bool>,
    ) {
        let Some(TypedValue::Text(item_id)) = row.get("item_id") else { return };
        if accepting_item_id.is_some_and(|accepts| !accepts(item_id)) {
            return;
        }
        let Some(TypedValue::Int(raw_index)) = row.get("vector_index") else { return };
        let Ok(vector_index) = u32::try_from(*raw_index) else { return };
        let Some(TypedValue::Blob(bytes)) = row.get("payload") else { return };
        if bytes.len() / 4 != probe.len() {
            return;
        }
        let distance = distance_from_bytes(probe, bytes, metric);
        top.offer(distance, bytes, item_id, vector_index);
    }
}
