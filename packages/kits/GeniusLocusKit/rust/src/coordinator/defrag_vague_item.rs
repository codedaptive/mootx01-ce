//! `EstateCoordinator::defrag_vague_item`: §5.2 defrag — compositionally cascade + re-consolidate
//! (no third mechanism).

use super::*;

impl EstateCoordinator {
    /// §5.2 defrag — compositionally cascade + re-consolidate (no third
    /// mechanism). `now_ms` is epoch milliseconds, forwarded unchanged.
    pub fn defrag_vague_item(
        &self,
        handle: &EstateHandle,
        vague_drawer_id: &str,
        now_ms: i64,
        config: &crate::brain::consolidation_cycle::ConsolidationConfig,
    ) -> Result<crate::brain::consolidation_cycle::ConsolidationSweepReport, VerbDispatchError>
    {
        let outcome = self.expunge(
            handle,
            vague_drawer_id,
            "defrag: cluster drift exceeded the D10 threshold",
            true,
            now_ms,
            // The daemon has no explicit unlock: `Elevated` posture, not exportable-only.
            locus_kit::adjectives::AdjectiveSensitivity::Elevated,
            false,
        )?;
        // Invariant (SPEC B-8b): an expunge that refused or skipped a
        // record is not a success. This path returns a
        // ConsolidationSweepReport, which cannot represent a partial cascade,
        // so a refusal or a skip must surface as an error rather than be
        // summarised away. Vague items are machine-generated and their
        // lineage should never contain a row that was ever accepted; if one
        // does (a user accepted a vague revision), the storage expunge
        // preserves it (LocusKit S-3) and defrag stops before re-consolidating. A
        // vague item that was itself ever accepted is refused outright and
        // the expunge above returns the error. A vague item, or a lineage
        // member, above the daemon's Elevated unlock is skipped by the storage
        // tombstone (LOCUSKIT_SPEC § B-8c) and defrag stops the same way.
        // The defrag call is not exportable-only, so `skipped_not_exportable`
        // is zero here; it is checked with the other counts so no skip of any
        // kind is summarised as a complete cascade.
        if !outcome.refused_sibling_ids.is_empty() || outcome.skipped_above_unlock != 0
            || outcome.skipped_not_exportable != 0
        {
            return Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "expunge".to_string(),
                reason: format!(
                    "defrag expunge of vague drawer {} was partial: {} \
                     lineage sibling(s) refused (ever accepted, an id that is not a UUID, \
                     or refused by the gate) and preserved ({}), {} record(s) skipped above \
                     the unlock, {} skipped as not public; the vague cascade cannot complete",
                    vague_drawer_id,
                    outcome.refused_sibling_ids.len(),
                    outcome.refused_sibling_ids.join(", "),
                    outcome.skipped_above_unlock,
                    outcome.skipped_not_exportable
                ),
            }));
        }
        self.consolidation_sweep_report(handle, now_ms, config, None)
    }
}
