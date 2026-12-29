//! The audit rounds of `AuditState`: audit new ids, serve the passed ones,
//! record a failed rerun.

use locus_kit::adjectives::AdjectiveSensitivity;
use uuid::Uuid;

use super::audit_state::AuditState;
use super::{diagnostic_line, ReadUnderGrantAdmission, ReadUnderGrantCandidate};

impl AuditState {
    /// Audits every restricted or secret candidate whose id has no outcome
    /// yet; `true` when one of them failed.
    pub(super) fn round<E>(
        &mut self,
        candidates: &[ReadUnderGrantCandidate],
        estate: Uuid,
        grant: Option<Uuid>,
        audit: &mut impl FnMut(&ReadUnderGrantCandidate) -> Result<(), E>,
    ) -> bool {
        let mut new_failure = false;
        for candidate in candidates.iter().filter(|candidate| needs_audit(candidate)) {
            if self.passed.contains(&candidate.id) || self.failed.contains(&candidate.id) {
                continue;
            }
            if audit(candidate).is_ok() {
                self.passed.insert(candidate.id.clone());
            } else {
                self.failed.insert(candidate.id.clone());
                self.lines.push(diagnostic_line(estate, &candidate.id, grant));
                new_failure = true;
            }
        }
        new_failure
    }

    /// Serves `candidates` in order, with every restricted or secret one whose
    /// audit did not pass removed.
    pub(super) fn finish(self, candidates: Vec<ReadUnderGrantCandidate>) -> ReadUnderGrantAdmission {
        let admitted = candidates
            .into_iter()
            .filter(|candidate| !needs_audit(candidate) || self.passed.contains(&candidate.id))
            .collect();
        ReadUnderGrantAdmission { admitted, failed_ids: self.failed, lines: self.lines }
    }

    /// Adds the stderr line for a failed rerun, every id lowercase, `none`
    /// when the grant has no id; the rerun's error is never in it.
    pub(super) fn rerun_failed(&mut self, estate: Uuid, grant: Option<Uuid>) {
        let grant = grant.map_or_else(|| "none".to_owned(), |id| id.to_string());
        self.lines.push(format!("[aria-mcp] sensitivity read-under-grant rerun failed: estate={estate} grant={grant}"));
    }
}

fn needs_audit(candidate: &ReadUnderGrantCandidate) -> bool {
    matches!(candidate.sensitivity, AdjectiveSensitivity::Restricted | AdjectiveSensitivity::Secret)
}
