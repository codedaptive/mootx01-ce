// audit/verifier/audit_chain_verifier.rs — the pure integrity walk: HLC
// monotonicity and content-hash fidelity per entry.

use super::AuditChainReport;
use crate::audit::{UnifiedAuditEntry, UnifiedAuditLog};

/// Verifies that a `UnifiedAuditLog`'s chain is intact. Pure — no I/O, no
/// shared state, deterministic given the log.
pub struct AuditChainVerifier;

impl AuditChainVerifier {
    /// Verify the log and return the integrity report.
    pub fn verify(log: &UnifiedAuditLog) -> AuditChainReport {
        let entries = log.ordered_entries();

        let (first, last) = match (entries.first(), entries.last()) {
            (Some(f), Some(l)) => (f, l),
            _ => {
                // Empty log: vacuously valid. No entry to date.
                return AuditChainReport {
                    valid: true,
                    entry_count: 0,
                    first_entry_at_millis: 0,
                    last_entry_at_millis: 0,
                    first_broken_at_millis: None,
                };
            }
        };

        let first_at = first.hlc.physical_time;
        let last_at = last.hlc.physical_time;
        let count = entries.len();

        let mut previous_hlc = None;
        for entry in &entries {
            // (2) HLC monotonicity — no reversal relative to the prior entry
            // in HLC order.
            if let Some(prev) = previous_hlc {
                if entry.hlc < prev {
                    return AuditChainReport {
                        valid: false,
                        entry_count: count,
                        first_entry_at_millis: first_at,
                        last_entry_at_millis: last_at,
                        first_broken_at_millis: Some(entry.hlc.physical_time),
                    };
                }
            }
            previous_hlc = Some(entry.hlc);

            // (1) Content-hash fidelity — recompute the id from the entry's
            // fields via the same content-hashing constructor that minted the
            // original id. An intact entry round-trips to an identical hash.
            let recomputed = UnifiedAuditEntry::new(
                entry.tier,
                entry.hlc,
                entry.verb,
                entry.row_id,
                entry.field_path.clone(),
                entry.before_value.clone(),
                entry.after_value.clone(),
                entry.origin_row_id,
            );
            if recomputed.id != entry.id {
                return AuditChainReport {
                    valid: false,
                    entry_count: count,
                    first_entry_at_millis: first_at,
                    last_entry_at_millis: last_at,
                    first_broken_at_millis: Some(entry.hlc.physical_time),
                };
            }
        }

        AuditChainReport {
            valid: true,
            entry_count: count,
            first_entry_at_millis: first_at,
            last_entry_at_millis: last_at,
            first_broken_at_millis: None,
        }
    }
}
