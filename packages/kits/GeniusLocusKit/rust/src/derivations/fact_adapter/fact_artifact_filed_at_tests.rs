// codechi:test rit
//! The fact-result wire form: `filedAt` in reference-date seconds, pinned by a shared fixture.

use locus_kit::kg_fact::KGFact;

use super::fact_artifact_bytes::fact_artifact_bytes;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../Tests/Fixtures/adr032033/P14-fact-artifact-filed-at.json")).unwrap()
}
/// The fixture fact as the fact duty stages it, filed at `millis`.
fn staged(f: &serde_json::Value, millis: i64) -> KGFact {
    let v = &f["fact"];
    let s = |k: &str| v[k].as_str().unwrap().to_owned();
    let i = |k: &str| v[k].as_i64().unwrap();
    let mut fact = KGFact::new(s("id"), s("subject"), s("predicate"), s("object"), s("sourceDrawerID"), millis);
    fact.added_by = s("addedBy"); fact.foreign_source_key = s("foreignSourceKey");
    fact.foreign_record_id = s("foreignRecordID"); fact.evidence_quote = s("evidenceQuote");
    fact.evidence_start = i("evidenceStart"); fact.evidence_end = i("evidenceEnd");
    fact.evidence_start_utf8_byte = i("evidenceStartUTF8Byte"); fact.evidence_end_utf8_byte = i("evidenceEndUTF8Byte");
    fact.source_digest = s("sourceDigest"); fact.extractor_provider_id = s("extractorProviderID");
    fact.extractor_model_id = s("extractorModelID"); fact.extractor_model_version = s("extractorModelVersion");
    fact.extraction_schema_version = s("extractionSchemaVersion"); fact.search_projection = s("searchProjection");
    fact.search_projection_version = s("searchProjectionVersion"); fact.adjective_bitmap = i("adjectiveBitmap");
    fact.operational_bitmap = i("operationalBitmap"); fact.provenance_bitmap = i("provenanceBitmap");
    fact
}
/// Both filing instants: the sub-second case, then the whole-second one.
#[test]
fn rust_writes_the_shared_wire_form() {
    let f = fixture();
    for case in [&f, &f["wholeSecond"]] {
        let bytes = fact_artifact_bytes(&[staged(&f, case["filedAtMillis"].as_i64().unwrap())]).unwrap();
        assert_eq!(String::from_utf8(bytes.clone()).unwrap(), case["rustArtifact"].as_str().unwrap());
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value[0]["filedAt"].as_f64(), case["wireFiledAt"].as_f64());
    }
}
