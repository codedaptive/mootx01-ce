use std::collections::BTreeSet;

use super::ReadUnderGrantCandidate;

/// What a read may serve: the admitted candidates in input order, the ids
/// whose audit failed, one diagnostic line per failed id, then one
/// rerun-failed line when a rerun failed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReadUnderGrantAdmission {
    pub admitted: Vec<ReadUnderGrantCandidate>,
    pub failed_ids: BTreeSet<String>,
    pub lines: Vec<String>,
}
