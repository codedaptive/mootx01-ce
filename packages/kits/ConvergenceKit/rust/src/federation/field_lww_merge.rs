use super::*;

// ─── pure fieldLevelLWW merge logic ───────────────────────────────────────────

/// Compute which columns from an incoming record should be applied to local
/// storage, given the local column HLC state.
///
/// With a present `incoming_column_hlcs` map (including an empty map):
///   - A locally stamped column absent from the map is not applied.
///   - A mapped column applies iff its incoming HLC >= its local HLC.
///   - A column without a local HLC always applies, and is stamped only when
///     the incoming map has an entry. An absent row therefore takes the full body.
///
/// With an omitted map, each column uses `incoming_row_hlc`: apply iff it is
/// >= the local HLC (or no local HLC exists), and persist it for applied columns.
///
/// The `>=` comparison relies on `PackedHLC`'s derived `Ord` (record/packed_hlc.rs), which
/// compares `physical_time`, `logical_count` and `node_id` in declaration order.
/// Both sides are full-width (see `read_fed_column_hlcs`), so the comparison is
/// lossless.
///
/// Returns `(columns_to_apply, updated_column_hlcs)`. The caller must:
///   1. Apply `columns_to_apply` to the application row (upsert).
///   2. Persist `updated_column_hlcs` to `_fed_sync_meta_cols`.
pub(super) fn field_lww_merge(
    incoming_values: BTreeMap<String, TypedValue>,
    incoming_column_hlcs: Option<&ColumnHLCMap>,
    incoming_row_hlc: PackedHLC,
    local_column_hlcs: &ColumnHLCMap,
) -> (BTreeMap<String, TypedValue>, ColumnHLCMap) {
    let mut columns_to_apply: BTreeMap<String, TypedValue> = BTreeMap::new();
    let mut updated_entries = local_column_hlcs.entries.clone();

    for (column, value) in incoming_values {
        let incoming_col_hlc = match incoming_column_hlcs {
            Some(map) => map.entries.get(&column).copied(),
            None => Some(incoming_row_hlc),
        };
        let should_apply = match (local_column_hlcs.entries.get(&column), incoming_col_hlc) {
            (Some(&local_hlc), Some(incoming_hlc)) => incoming_hlc >= local_hlc,
            (Some(_), None) => false,
            (None, _) => true,
        };

        if should_apply {
            columns_to_apply.insert(column.clone(), value);
            if let Some(hlc) = incoming_col_hlc {
                updated_entries.insert(column, hlc);
            }
        }
    }

    (columns_to_apply, ColumnHLCMap { entries: updated_entries })
}
