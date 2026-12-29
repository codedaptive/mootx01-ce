use super::*;

/// The whole-record float (`vectors` kind 1) and `hnsw_graph` row counts of
/// an estate, read through a connection of its own that is dropped before
/// the caller opens the estate. Zero when the vector tier was never
/// registered (a Locus-only estate has no `vectors` table).
pub(super) fn whole_record_row_counts(path: &str, now: i64) -> Result<(usize, usize), StepCause> {
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
    use persistence_kit::{Column, StoragePredicate, TypedValue};
    use synapsekit::engine::payload::VectorKind;
    use synapsekit::VectorStore;

    let store = SqliteDrawerStore::from_path(path, now, None, 5.0).map_err(StepCause::owner_display)?;
    let storage = store.storage().ok_or_else(|| StepCause::refused("drawer store exposes no storage"))?;
    if storage
        .current_schema_version_for(VectorStore::KIT_ID)
        .map_err(StepCause::owner_debug)?
        == 0
    {
        return Ok((0, 0));
    }
    let float_rows = storage
        .row_store()
        .count(
            "vectors",
            Some(&StoragePredicate::Eq(
                Column::new("vectors", "kind"),
                TypedValue::Int(VectorKind::Float32.raw()),
            )),
        )
        .map_err(StepCause::owner_debug)?;
    let graph_rows = storage
        .row_store()
        .count("hnsw_graph", None)
        .map_err(StepCause::owner_debug)?;
    Ok((float_rows, graph_rows))
}
