use super::*;

impl KGFact {
    /// The source owns access policy and provenance at publication. Use this
    /// same representation before signing an artifact and when saving its facts.
    /// A superseded source remains evidence; its lifecycle is not the claim's.
    pub fn normalized_for_source(&self, adjective_bitmap: i64, provenance: i64) -> Self {
        let mut fact = self.clone();
        fact.adjective_bitmap = Self::normalized_adjective_bitmap(adjective_bitmap);
        fact.provenance_bitmap = provenance;
        fact
    }

    /// This candidate under a stored fact's identity (LOCUSKIT_SPEC
    /// § FACT_EXTRACTION, Identity refresh): the stored id and the stored
    /// history fields (`added_by`, the two foreign keys, `filed_at`), every
    /// other field the candidate's. The staged artifact then agrees with the
    /// row a refresh leaves on the claim, the history fields and every
    /// refreshed column; the row keeps its own review state, access bits,
    /// provenance and bit 13 (a receiver masks bits 14 and 15).
    pub fn with_inherited_identity(&self, stored: &KGFact) -> Self {
        let mut fact = self.clone();
        fact.id = stored.id.clone();
        fact.added_by = stored.added_by.clone();
        fact.foreign_source_key = stored.foreign_source_key.clone();
        fact.foreign_record_id = stored.foreign_record_id.clone();
        fact.filed_at = stored.filed_at;
        fact
    }

    /// This candidate carrying only a stored fact's id: the form staged for a
    /// match against a withdrawn row, which publication leaves untouched.
    pub fn with_id(&self, id: &str) -> Self {
        let mut fact = self.clone();
        fact.id = id.to_owned();
        fact
    }

    /// The adjective bitmap a fact takes from a source carrying
    /// `adjective_bitmap`: the same bits, except that a superseded source's
    /// state field (bits 0-5) becomes active (raw 0). The one rule behind
    /// `normalized_for_source`; the fact publication guard compares two source
    /// bitmaps through it.
    pub fn normalized_adjective_bitmap(adjective_bitmap: i64) -> i64 {
        if adjective_bitmap & 63 == crate::adjectives::State::Superseded.raw_value() {
            adjective_bitmap & !63
        } else { adjective_bitmap }
    }

    /// Construct a fact with all-zero bitmaps and empty provenance strings.
    ///
    /// Rust has no default arguments, so callers that record a filing host or
    /// a foreign palace origin set those fields with struct-update syntax on
    /// the returned value.
    pub fn new(
        id: String,
        subject: String,
        predicate: String,
        object: String,
        source_drawer_id: String,
        filed_at: i64,
    ) -> Self {
        KGFact {
            id,
            subject,
            predicate,
            object,
            source_drawer_id,
            added_by: String::new(),
            foreign_source_key: String::new(),
            foreign_record_id: String::new(),
            evidence_quote: String::new(),
            evidence_start: -1,
            evidence_end: -1,
            evidence_start_utf8_byte: -1,
            evidence_end_utf8_byte: -1,
            source_digest: String::new(),
            extractor_provider_id: String::new(),
            extractor_model_id: String::new(),
            extractor_model_version: String::new(),
            extraction_schema_version: String::new(),
            search_projection: String::new(),
            search_projection_version: String::new(),
            adjective_bitmap: 0,
            operational_bitmap: 0,
            provenance_bitmap: 0,
            template_bitmap: 0,
            filed_at,
        }
    }
}
