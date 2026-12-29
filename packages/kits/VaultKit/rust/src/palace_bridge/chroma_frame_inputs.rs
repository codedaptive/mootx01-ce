use std::collections::{HashMap, HashSet};

use crate::vault_bridge::ImportReport;

pub(super) struct ChromaFrameInputs<'i> {
    pub(super) embedding_id: &'i str,
    pub(super) metadata: &'i HashMap<String, String>,
    pub(super) now: i64,
    pub(super) report: &'i mut ImportReport,
    pub(super) present_ids: &'i mut HashSet<String>,
}
