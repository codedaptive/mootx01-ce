//! KG fact row encoding and decoding.
use super::*;

pub(super) fn kg_fact_values(f: &KGFact) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Text(f.id.clone()));
    m.insert("subject".to_string(), TypedValue::Text(f.subject.clone()));
    m.insert(
        "predicate".to_string(),
        TypedValue::Text(f.predicate.clone()),
    );
    m.insert("object".to_string(), TypedValue::Text(f.object.clone()));
    m.insert(
        "sourceDrawerID".to_string(),
        TypedValue::Text(f.source_drawer_id.clone()),
    );
    m.insert(
        "addedBy".to_string(),
        TypedValue::Text(f.added_by.clone()),
    );
    m.insert(
        "foreignSourceKey".to_string(),
        TypedValue::Text(f.foreign_source_key.clone()),
    );
    m.insert(
        "foreignRecordID".to_string(),
        TypedValue::Text(f.foreign_record_id.clone()),
    );
    m.insert("evidenceQuote".to_string(), TypedValue::Text(f.evidence_quote.clone()));
    m.insert("evidenceStart".to_string(), TypedValue::Int(f.evidence_start));
    m.insert("evidenceEnd".to_string(), TypedValue::Int(f.evidence_end));
    m.insert("evidenceStartUTF8Byte".to_string(), TypedValue::Int(f.evidence_start_utf8_byte));
    m.insert("evidenceEndUTF8Byte".to_string(), TypedValue::Int(f.evidence_end_utf8_byte));
    m.insert("sourceDigest".to_string(), TypedValue::Text(f.source_digest.clone()));
    m.insert("extractorProviderID".to_string(), TypedValue::Text(f.extractor_provider_id.clone()));
    m.insert("extractorModelID".to_string(), TypedValue::Text(f.extractor_model_id.clone()));
    m.insert("extractorModelVersion".to_string(), TypedValue::Text(f.extractor_model_version.clone()));
    m.insert("extractionSchemaVersion".to_string(), TypedValue::Text(f.extraction_schema_version.clone()));
    m.insert("searchProjection".to_string(), TypedValue::Text(f.search_projection.clone()));
    m.insert("searchProjectionVersion".to_string(), TypedValue::Text(f.search_projection_version.clone()));
    m.insert(
        "adjectiveBitmap".to_string(),
        TypedValue::Bitmap(f.adjective_bitmap),
    );
    // Bit 14 (`FACT_VECTORS_INDEXED_FLAG`) is masked off every insert: a
    // row that is being written now has no span vectors yet, whatever the
    // caller's value carried (an exported fact, a copied bitmap). Bits 17-36
    // (`ACCESS_FLOOR_MASK`) too: a fact's filed-access floor is recorded only
    // by this device's own writers (the re-grade, the inbound seam and the
    // upgrade repair); a row filed here holds its filed access, which no write
    // moves before the first re-grade reads its floor against its source.
    // Both insert paths (`add_kg_fact` and the extraction publication) build
    // their values here.
    m.insert(
        "operationalBitmap".to_string(),
        TypedValue::Bitmap(f.operational_bitmap & !(KGFact::FACT_VECTORS_INDEXED_FLAG | KGFact::ACCESS_FLOOR_MASK)),
    );
    m.insert(
        "provenanceBitmap".to_string(),
        TypedValue::Bitmap(f.provenance_bitmap),
    );
    m.insert("template_bitmap".to_string(), TypedValue::Bitmap(f.template_bitmap));
    m.insert("filedAt".to_string(), TypedValue::Timestamp(f.filed_at));
    m
}

pub(super) fn kg_fact_from_row(row: &StorageRow) -> KGFact {
    KGFact {
        id: string_value_of(row.get("id")),
        subject: string_value_of(row.get("subject")),
        predicate: string_value_of(row.get("predicate")),
        object: string_value_of(row.get("object")),
        source_drawer_id: string_value_of(row.get("sourceDrawerID")),
        added_by: string_value_of(row.get("addedBy")),
        foreign_source_key: string_value_of(row.get("foreignSourceKey")),
        foreign_record_id: string_value_of(row.get("foreignRecordID")),
        evidence_quote: string_value_of(row.get("evidenceQuote")),
        evidence_start: i64_value_of(row.get("evidenceStart")),
        evidence_end: i64_value_of(row.get("evidenceEnd")),
        evidence_start_utf8_byte: i64_value_of(row.get("evidenceStartUTF8Byte")),
        evidence_end_utf8_byte: i64_value_of(row.get("evidenceEndUTF8Byte")),
        source_digest: string_value_of(row.get("sourceDigest")),
        extractor_provider_id: string_value_of(row.get("extractorProviderID")),
        extractor_model_id: string_value_of(row.get("extractorModelID")),
        extractor_model_version: string_value_of(row.get("extractorModelVersion")),
        extraction_schema_version: string_value_of(row.get("extractionSchemaVersion")),
        search_projection: string_value_of(row.get("searchProjection")),
        search_projection_version: string_value_of(row.get("searchProjectionVersion")),
        adjective_bitmap: i64_value_of(row.get("adjectiveBitmap")),
        operational_bitmap: i64_value_of(row.get("operationalBitmap")),
        provenance_bitmap: i64_value_of(row.get("provenanceBitmap")),
        template_bitmap: i64_value_of(row.get("template_bitmap")),
        filed_at: i64_value_of(row.get("filedAt")),
    }
}
