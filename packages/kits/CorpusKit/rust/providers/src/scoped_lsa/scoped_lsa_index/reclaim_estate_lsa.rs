//! `ScopedLsaIndex::reclaim_estate_lsa`.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::super::{owned_building_generation, settle_owned_shadow};
use super::ScopedLsaIndex;

impl ScopedLsaIndex {
    /// Reclaims the legacy estate-wide `lsa-v1` model when it has a building
    /// shadow, a provider row, or serving vectors, which it asks SynapseKit's
    /// `has_serving_vectors`. An unfinished build is resumed and published at the
    /// same generation (CORPUSKIT_SPEC B-30).
    /// Guard reads share the settled path with resume, empty and publish, so a
    /// failure attempts to abandon the shadow and returns the original error. With no reclaim
    /// signal, this returns without beginning a shadow or writing anything.
    /// The registry row stays so a later begin allocates above every issued
    /// number (SYNAPSEKIT_SPEC B-16d, S-288). That row alone is not a reclaim
    /// signal: otherwise every GLK maintenance pass would issue a new number.
    /// SynapseKit's shadow-busy refusal from `has_serving_vectors` returns as `Err`.
    pub fn reclaim_estate_lsa(&self) -> Result<(), String> {
        let legacy = "lsa-v1";
        // The Find step of CORPUSKIT_SPEC B-30: the first statement of the reclaim.
        let resumable = owned_building_generation(&self.vectors, legacy)?;
        // Meta comes before basis so the deletes below remove a basis's meta row
        // before its parts: an interrupted reclaim leaves parts with no meta (a
        // retrain owed), never meta with no parts.
        let provider_tables = [
            "corpus_provider_basis_meta",
            "corpus_provider_basis",
            "corpus_provider_counts",
            "corpus_provider_count_references",
            "corpus_provider_vocab",
            "corpus_provider_coverage",
        ];
        // `true` when this call reclaimed `lsa-v1`; `false` when there was nothing to
        // reclaim and no shadow was begun.
        let outcome = (|| -> Result<bool, String> {
            let mut has_provider_rows = false;
            // Read the provider tables first even with an owned shadow, so their failures
            // settle through the same abandon path as failures during the reclaim.
            for table in provider_tables {
                if !self.storage.row_store().query(
                    table,
                    Some(&StoragePredicate::Eq(
                        Column::new(table, "model_id"), TypedValue::Text(legacy.into()),
                    )),
                    &[], Some(1), None,
                ).map_err(|e| e.to_string())?.is_empty() {
                    has_provider_rows = true;
                    break;
                }
            }
            // Superseded vector rows belong to SynapseKit's reclaim. `has_serving_vectors`
            // counts only decodable rows at the serving generation and takes shadow
            // admission, so it can return SynapseKit's shadow-busy refusal, which comes
            // back as `Err` through the settle path.
            if resumable.is_none()
                && !has_provider_rows
                && !self.vectors.has_serving_vectors(legacy).map_err(|e| format!("{e:?}"))?
            {
                return Ok(false);
            }
            // Resume an unfinished lsa-v1 shadow, or begin a new one.
            if resumable.is_none() {
                self.vectors.begin_shadow_generation(&[legacy]).map_err(|e| format!("{e:?}"))?;
            }
            self.vectors.replace_model_vectors(legacy, &[]).map_err(|e| format!("{e:?}"))?;
            self.vectors.publish_shadow_generation(&[legacy]).map_err(|e| format!("{e:?}"))?;
            Ok(true)
        })();
        // Both Ok values count as completed: a reclaim that published has nothing left
        // to abandon, and one with nothing to reclaim began no shadow.
        let reclaimed = settle_owned_shadow(&self.vectors, legacy, outcome, |_| true)?;
        if !reclaimed { return Ok(()); }
        for table in provider_tables {
            self.storage.row_store().delete(table, &StoragePredicate::Eq(Column::new(table, "model_id"), TypedValue::Text(legacy.into()))).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
