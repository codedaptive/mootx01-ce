use std::collections::BTreeMap;

// MARK: - Report

/// Counts returned by a seed-file import run. Unlike `ImportReport` there
/// are no skip counters for bad records: a file either lands whole or errors
/// with zero writes. The only thing an import leaves alone is a record the
/// estate already holds exactly as the seed says (an earlier run of the same
/// seed that stopped part way), counted in the `*_already_present` fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JsonImportReport {
    /// The seed file's `name`, carried into the receipt for traceability.
    pub seed_name: String,
    /// Drawers captured by this call. `drawers_written +
    /// drawers_already_present` is `records.len()` on success.
    pub drawers_written: usize,
    /// Records skipped because the estate already holds a live row for the
    /// record's lineage that is the record exactly (see `first_mismatch`): an
    /// earlier run of this seed wrote it.
    pub drawers_already_present: usize,
    /// KG facts filed from the `facts` section by this call.
    pub facts_written: usize,
    /// Facts skipped because an active fact with the same subject, predicate
    /// and object is already anchored to the record's drawer.
    pub facts_already_present: usize,
    /// Tunnels created from the `tunnels` section by this call.
    pub tunnels_created: usize,
    /// Tunnels skipped because an active tunnel of the same kind (and label,
    /// when the seed gives one) already joins the two records' drawers.
    pub tunnels_already_present: usize,
    /// Drawers enqueued for semantic encoding by the phase-7 deferred
    /// sweep.
    pub enqueued_for_encode: usize,
    /// Lowercase-hex SHA-256 of the seed file's exact input bytes, carried
    /// into the audit receipt so any estate is traceable to the seed file
    /// that built it.
    pub seed_sha256: String,
    /// Schema v1.1: records that carried a `subject` and whose stored
    /// subject is that subject: written via `set_subject_representation`
    /// with pipeline `import-v1` by this call, or already stored by an
    /// earlier run.
    pub subjects_provided: i64,
    /// Schema v1.1: records without a `subject` in the file (subject
    /// debt to be resolved by the backfill daemon). Equals
    /// `drawers_written - subjects_provided`.
    pub subjects_debt: i64,
    /// Seed `record.id` → the drawer id of its row: minted by this call's
    /// capture, or the id an earlier run minted for a record already present.
    ///
    /// Drawer ids cannot be derived client-side: a record's lineage is
    /// deterministic (FNV-1a-128 of the record id) but `capture_batch` mints
    /// the drawer id fresh at insert, and no recall surface addresses a drawer
    /// by lineage. Without this map a caller that needs to address what it
    /// just imported has to re-discover each drawer by searching for its own
    /// content — which cannot be made exact, because ranking decides what
    /// comes back. The pipeline already builds this map to resolve fact and
    /// tunnel endpoints; carrying it out costs nothing.
    pub drawer_id_by_record_id: BTreeMap<String, String>,
}
