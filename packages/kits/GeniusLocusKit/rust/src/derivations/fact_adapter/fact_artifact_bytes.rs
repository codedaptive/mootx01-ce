//! `fact_artifact_bytes`: the `facts-v1` artifact's canonical bytes.

use locus_kit::kg_fact::KGFact;

use crate::derivations::{DerivationIdentity};

pub(super) fn fact_artifact_bytes(facts: &[KGFact]) -> Result<Vec<u8>,crate::derivations::DerivationStoreError> {
    let values: Vec<_> = facts.iter().map(|fact| { let mut value = serde_json::json!({
        "id":fact.id,"subject":fact.subject,"predicate":fact.predicate,"object":fact.object,
        "sourceDrawerID":fact.source_drawer_id,"addedBy":fact.added_by,
        "foreignSourceKey":fact.foreign_source_key,"foreignRecordID":fact.foreign_record_id,
        "evidenceQuote":fact.evidence_quote,"evidenceStart":fact.evidence_start,"evidenceEnd":fact.evidence_end,
        "evidenceStartUTF8Byte":fact.evidence_start_utf8_byte,"evidenceEndUTF8Byte":fact.evidence_end_utf8_byte,
        "sourceDigest":fact.source_digest,"extractorProviderID":fact.extractor_provider_id,
        "extractorModelID":fact.extractor_model_id,"extractorModelVersion":fact.extractor_model_version,
        "extractionSchemaVersion":fact.extraction_schema_version,"searchProjection":fact.search_projection,
        "searchProjectionVersion":fact.search_projection_version,"adjectiveBitmap":fact.adjective_bitmap,
        "operationalBitmap":fact.operational_bitmap,"provenanceBitmap":fact.provenance_bitmap,
        "filedAt":fact.filed_at as f64 / 1000.0 - 978_307_200.0
    });
        // Written only when a template is recorded, so a fact without one keeps its
        // artifact digest.
        if fact.template_bitmap != 0 { value["templateBitmap"] = fact.template_bitmap.into(); }
        value }).collect();
    DerivationIdentity::canonical_data(&values)
}
