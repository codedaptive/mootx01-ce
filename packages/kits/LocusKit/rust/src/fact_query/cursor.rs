use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Cursor { pub(super) filter_digest: String, pub(super) snapshot_revision: String, pub(super) last_source_id: String, pub(super) last_fact_id: String }
