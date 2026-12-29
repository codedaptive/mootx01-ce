//! `EstateCoordinator::withdraw_kg_fact`: Retire a KGFact by transitioning its state to `Withdrawn`
//! and writing a sealed audit row.

use super::*;

impl EstateCoordinator {
    // MARK: - withdraw_kg_fact

    /// Retire a KGFact by transitioning its state to `Withdrawn` and writing a
    /// sealed audit row. Routes through `AuditGate::admit` (verb `retract`;
    /// the gate admits it from active, pending, contested or accepted to
    /// withdrawn). `changed_by` names the actor;
    /// `reason` is optional human-readable context. The row is preserved for
    /// audit purposes; `g_state_cluster` rises to 18 which excludes the fact
    /// from the active-recall filter. Delegates to `Estate::withdraw_kg_fact`.
    ///
    /// After the withdrawal commits, the fact's span vectors are deleted
    /// under every encoder lane and its bit 14 (`FACT_VECTORS_INDEXED_FLAG`)
    /// cleared (`delete_fact_vectors`). A failed delete does not fail the
    /// retirement, which has already committed: the bit stays set and the
    /// span-encode duty's retired-fact sweep deletes the rows.
    pub fn withdraw_kg_fact(
        &self,
        handle: &EstateHandle,
        id: &str,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;

        // Sensitivity ceiling: refuse Restricted/Secret targets
        // by routing through remap with LocusKitError::InvalidContent, matching
        // exactly the path the absent-fact case takes. O(n) linear scan via
        // all_kg_facts_including_retired is acceptable for an infrequent write
        // verb; get_kg_fact is not exposed on Estate from the genius_locus_kit
        // crate. raw_value comparison (not is_bulk_exportable) is used so a
        // future change to the bulk-export tier cannot silently shift this
        // security boundary. A genuine read ERROR must propagate (fail-closed);
        // swallowing it with ok() would skip the ceiling check entirely.
        let facts = estate
            .all_kg_facts_including_retired()
            .map_err(|e| VerbDispatchError::from(remap("retireKGFact", "", e)))?;
        if let Some(fact) = facts.iter().find(|f| f.id == id) {
            if fact.adjective_sensitivity().raw_value()
                > locus_kit::adjectives::AdjectiveSensitivity::Elevated.raw_value()
            {
                return Err(VerbDispatchError::from(remap(
                    "retireKGFact",
                    "",
                    LocusKitError::InvalidContent(format!("kgFact not found: {id}")),
                )));
            }
        }

        estate
            .withdraw_kg_fact(id, changed_by, reason, now)
            .map_err(|e| VerbDispatchError::from(remap("retireKGFact", "", e)))?;

        if let Some(vector_store) = self.vector_stores.get(handle) {
            if let Err(error) = self.delete_fact_vectors(handle, vector_store, id) {
                eprintln!(
                    "[glk] withdraw_kg_fact: span vector delete for fact {id} failed ({error:?}) — the span-encode duty's retired-fact sweep retries"
                );
            }
        }
        Ok(())
    }
}
