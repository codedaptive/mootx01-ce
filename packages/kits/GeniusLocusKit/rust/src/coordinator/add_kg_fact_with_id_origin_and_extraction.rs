//! `EstateCoordinator::add_kg_fact_with_id_origin_and_extraction`: File a source-grounded
//! machine-extracted KGFact through the same composed capture door used by manual and imported
//! facts.

use super::*;

impl EstateCoordinator {
    /// File a source-grounded machine-extracted KGFact through the same
    /// composed capture door used by manual and imported facts. Every other
    /// `add_kg_fact*` entry point delegates here, so this is the one fact
    /// filing verb.
    ///
    /// Fact vectors: once the row is stored, and when the estate has a
    /// registered span encoder and vector store, the fact's two span vectors
    /// (subject half, body half; `fact_vectors.rs`) are encoded and written
    /// and its bit 14 (`FACT_VECTORS_INDEXED_FLAG`) set. With no encoder, or
    /// when encoding fails, the fact still files and owes its vectors, which
    /// the span-encode duty pays; filing never fails because of vectors. The
    /// returned value is the row as inserted, bit 14 clear: the indexing
    /// state is derived data read from the store.
    #[allow(clippy::too_many_arguments)]
    pub fn add_kg_fact_with_id_origin_and_extraction(
        &self,
        handle: &EstateHandle,
        id: &str,
        subject: &str,
        predicate: &str,
        object: &str,
        source_drawer_id: &str,
        origin: &locus_kit::kg_fact::KGFactOrigin,
        extraction: &locus_kit::kg_fact::KGFactExtractionMetadata,
        now: i64,
    ) -> Result<locus_kit::kg_fact::KGFact, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        // A fact drawn from a drawer is as sensitive as the drawer it came
        // from, so it inherits that drawer's adjective and provenance bitmaps
        // verbatim. Loading by id deliberately bypasses the recall sensitivity
        // ceiling: the bitmaps are being copied onto the fact, not disclosed,
        // and a Restricted/Secret source is exactly the case that must be
        // carried through. An unresolvable anchor fails the write rather than
        // filing at the Normal default — that default would disclose material
        // the source drawer restricts.
        let (adjective_bitmap, provenance_bitmap) = if source_drawer_id.is_empty() {
            (0, 0)
        } else {
            let found = estate
                .get_drawers(&[source_drawer_id])
                .map_err(|e| VerbDispatchError::from(remap("captureKGFact", "", e)))?;
            match found.first() {
                Some(d) => (d.adjective_bitmap, d.provenance),
                None => {
                    return Err(VerbDispatchError::SourceDrawerNotFound {
                        drawer_id: source_drawer_id.to_string(),
                    })
                }
            }
        };
        let fact = locus_kit::kg_fact::KGFact {
            added_by: origin.added_by.clone(),
            foreign_source_key: origin.foreign_source_key.clone(),
            foreign_record_id: origin.foreign_record_id.clone(),
            adjective_bitmap,
            evidence_quote: extraction.evidence_quote.clone(),
            evidence_start: extraction.evidence_start,
            evidence_end: extraction.evidence_end,
            evidence_start_utf8_byte: extraction.evidence_start_utf8_byte,
            evidence_end_utf8_byte: extraction.evidence_end_utf8_byte,
            source_digest: extraction.source_digest.clone(),
            extractor_provider_id: extraction.extractor_provider_id.clone(),
            extractor_model_id: extraction.extractor_model_id.clone(),
            extractor_model_version: extraction.extractor_model_version.clone(),
            extraction_schema_version: extraction.extraction_schema_version.clone(),
            search_projection: extraction.search_projection.clone(),
            search_projection_version: extraction.search_projection_version.clone(),
            // Bit 14 is derived vector-index state, never caller input: the
            // store masks it off the insert, and the returned value says so.
            operational_bitmap: extraction.operational_bitmap
                & !locus_kit::kg_fact::KGFact::FACT_VECTORS_INDEXED_FLAG,
            provenance_bitmap,
            template_bitmap: extraction.template_bitmap,
            ..locus_kit::kg_fact::KGFact::new(
                id.to_string(),
                subject.to_string(),
                predicate.to_string(),
                object.to_string(),
                source_drawer_id.to_string(),
                now,
            )
        };
        estate.add_kg_fact(&fact).map_err(|e| VerbDispatchError::from(remap("captureKGFact", "", e)))?;
        self.duty_batch_ran(handle, crate::brain::duty_queue::DutyKind::SpanEncode);
        self.note_facts_published(handle).map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
            verb: "captureKGFact".to_string(), reason: e.to_string() }))?;
        self.write_fact_vectors_inline(handle, &fact, now);
        Ok(fact)
    }
}
