// Reads that bypass the probe, and report access.
use super::*;

// ─── Reads that bypass the probe ─────────────────────────────────────────────

pub(crate) fn counts_key(model_id: &str, model_version: &str) -> StoragePredicate {
    StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new(COUNTS, "model_id"), text(model_id)),
        StoragePredicate::Eq(Column::new(COUNTS, "model_version"), text(model_version)),
    ])
}

pub(crate) fn raw_counts_row_present(est: &Estate, model_id: &str, model_version: &str) -> bool {
    est.base
        .row_store()
        .count(COUNTS, Some(&counts_key(model_id, model_version)))
        .expect("count the counts key")
        > 0
}

pub(crate) type Row = BTreeMap<String, TypedValue>;

/// Every row of every table, sorted within each table. Comparing two snapshots shows
/// any change to any table, including the tables the upgrade must not touch.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Snapshot(pub(crate) Vec<(&'static str, Row)>);

pub(crate) fn snapshot(storage: &Arc<dyn Storage>) -> Snapshot {
    let rows = storage.row_store();
    let mut out = Vec::new();
    for table in ALL_TABLES {
        let mut table_rows: Vec<Row> = rows
            .query(table, None, &[], None, None)
            .expect("snapshot read")
            .into_iter()
            .map(|row| row.values)
            .collect();
        table_rows.sort_by_key(|row| format!("{row:?}"));
        out.extend(table_rows.into_iter().map(|row| (table, row)));
    }
    Snapshot(out)
}

pub(crate) fn row_has_key(row: &Row, model_id: &str, model_version: &str) -> bool {
    row.get("model_id") == Some(&text(model_id))
        && row.get("model_version") == Some(&text(model_version))
}

/// The snapshot with the named counts rows taken out. This is the expected state
/// after a delete of exactly those keys.
pub(crate) fn without_counts_keys(snapshot: &Snapshot, keys: &[(&str, &str)]) -> Snapshot {
    Snapshot(
        snapshot
            .0
            .iter()
            .filter(|(table, row)| {
                !(*table == COUNTS
                    && keys
                        .iter()
                        .any(|(model_id, model_version)| row_has_key(row, model_id, model_version)))
            })
            .cloned()
            .collect(),
    )
}

// ─── Report access ───────────────────────────────────────────────────────────

pub(crate) fn find<'a>(
    report: &'a CorpusCountsUpgradeReport,
    model_id: &str,
    model_version: &str,
) -> Option<&'a CorpusCountsUpgradeObservation> {
    report
        .observations
        .iter()
        .find(|obs| obs.model_id == model_id && obs.model_version == model_version)
}

pub(crate) fn must_find<'a>(
    report: &'a CorpusCountsUpgradeReport,
    model_id: &str,
    model_version: &str,
) -> &'a CorpusCountsUpgradeObservation {
    find(report, model_id, model_version)
        .unwrap_or_else(|| panic!("no observation for {model_id}@{model_version} in {report:?}"))
}
