use super::derivation_checks::{accepted_standing, equals, AcceptedStanding};
use crate::{EstateCoordinator, EstateHandle};
use crate::derivations::DerivationStore;
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter as A;
use persistence_kit::TypedValue;

impl EstateCoordinator {
    pub(crate) fn lattice_score_owed_count_until(
        &self, handle: &EstateHandle, should_continue: &dyn Fn() -> bool,
    ) -> Result<Option<usize>, String> {
        let Some(activation) = self.lattice_scorers.get(handle) else { return Ok(Some(0)); };
        let storage = self.inventory_snapshot_storage(handle).map_err(|e|e.to_string())?;
        let estate = self.estate_for(handle).map_err(|e|e.to_string())?;
        let derivations = DerivationStore::new(storage.clone());
        let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        let mut scanned = 0; let mut owed = 0; let mut cursor: Option<String> = None;
        while scanned < 4_096 {
            let page = estate.active_drawers_after(cursor.as_deref(), (4_096 - scanned).min(256))
                .map_err(|e|e.to_string())?;
            if page.is_empty() { return Ok(Some(owed)); }
            cursor = page.last().map(|source| source.id.clone());
            for source in page {
                if !should_continue() { return Ok(None); }
                scanned += 1;
                if !A::eligible(source.adjective_bitmap, source.tombstoned_at.is_some())
                    || source.content.is_empty() { continue; }
                let work = A::work_key(A::source_revision(&estate_id, &source), &activation.policy);
                if matches!(accepted_standing(&derivations, &work, &source, &activation.catalog, &activation.policy)?,
                    AcceptedStanding::Readable) { continue; }
                let prior = storage.row_store().query("derivation_results",
                    Some(&equals("derivation_results", "work_key_digest",
                        &work.digest().map_err(|e|e.to_string())?)), &[], None, None)
                    .map_err(|e|e.to_string())?;
                let settled = prior.iter().any(|row| matches!(row.get("outcome"),
                    Some(TypedValue::Text(value)) if value == "filtered_negative" || value == "unsupported"));
                if !settled { owed += 1; }
            }
        }
        Ok(Some(owed.max(1)))
    }
}
