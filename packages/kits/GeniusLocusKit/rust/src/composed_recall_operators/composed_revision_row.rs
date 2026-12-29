// ComposedRevisionRow: a member drawer's revision facts as apply_revisions reads them.

/// A member drawer's revision facts as `apply_revisions` reads them: its
/// lineage and its raw lifecycle state (`State::raw_value`). `apply_revisions`
/// decodes the raw through LocusKit's public `State`: a Cluster-A state is
/// living, `Superseded` is superseded, and every other raw (retired, rejected,
/// tombstoned or undeclared) takes no part in revision marking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposedRevisionRow {
    /// The drawer's storage id.
    pub id: String,
    /// The drawer's content lineage (`lineage_id`), lowercased.
    pub lineage: String,
    /// The drawer's raw lifecycle state.
    pub state_raw: i64,
}
