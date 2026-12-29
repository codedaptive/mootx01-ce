// codechi:test rit
//! The positions of every received document are complete.
//! Over 150 lines: the tests of the received documents' positions; the conversion splits a test file only past 300 lines.

use std::collections::BTreeSet;

use super::*;
use std::collections::BTreeMap;
use crate::derivations::{DerivationCoverage, DerivationResult, SourceByteRange};
use super::Step::{AnyIndex, AnyKey, Index, Key};
use crate::derivations::{DerivationArtifactRef, DerivationOutcome, SourceRevision, WorkKey};
use fact_extraction_kit::{CanonicalFactModality, CanonicalFactPolarity, CanonicalFactValue, CanonicalFactValueType,
    CanonicalTemporalPrecision, FactAssertionKind, FactSourceSpan, FactTemplatePayload, SourceAttributionProof};
use lattice_lib::lattice_scoring::{LatticeScore, LatticeScoreCoverage, LatticeScoreDisposition, LatticeScoreKind,
    LatticeScoreResult};
use locus_kit::kg_fact::KGFact;

type Paths = BTreeSet<Vec<Step>>;

/// The classified paths of one document.
#[derive(Default)]
struct Fields { dictionaries: Paths, identifiers: Paths, integers: Paths, texts: Paths, numbers: Paths, nullable_texts: Paths }
impl Fields {
    fn path(at: &[Step], key: Option<&'static str>) -> Vec<Step> { [at, &key.map(Key).into_iter().collect::<Vec<_>>()].concat() }
    fn map(&mut self, at: &[Step], key: &'static str) { self.dictionaries.insert(Self::path(at, Some(key))); }
    fn ids(&mut self, at: &[Step], keys: &[&'static str]) { for k in keys { self.identifiers.insert(Self::path(at, Some(k))); } }
    fn ints(&mut self, at: &[Step], keys: &[&'static str]) { for k in keys { self.integers.insert(Self::path(at, Some(k))); } }
    fn texts(&mut self, at: &[Step], keys: &[&'static str]) { for k in keys { self.texts.insert(Self::path(at, Some(k))); } }
    fn nums(&mut self, at: &[Step], keys: &[&'static str]) { for k in keys { self.numbers.insert(Self::path(at, Some(k))); } }
    /// Asserts the classification equals the lists for `document`.
    fn assert_lists(&self, document: Document) {
        let set = |list: Vec<Vec<Step>>| list.into_iter().collect::<Paths>();
        assert_eq!(self.dictionaries, set(dictionary_positions(document)), "{document:?} dictionaries");
        assert_eq!(self.identifiers, set(identifier_positions(document)), "{document:?} identifiers");
        assert_eq!(self.integers, set(integer_positions(document)), "{document:?} integers");
        assert_eq!(self.texts, set(text_positions(document)), "{document:?} texts");
        assert_eq!(self.numbers, set(number_positions(document)), "{document:?} numbers");
        assert!(self.identifiers.is_disjoint(&self.texts), "{document:?}");
        assert!(self.nullable_texts.is_disjoint(&self.texts), "{document:?}");
    }
}

fn byte_range(r: &SourceByteRange, at: &[Step], f: &mut Fields) {
    let SourceByteRange { start, end } = r;
    let _: (&i64, &i64) = (start, end);
    f.ints(at, &["start", "end"]);
}
/// A `DerivationCoverage` at `at`.
fn coverage(c: &DerivationCoverage, at: &[Step], f: &mut Fields) {
    let DerivationCoverage { requested_shape_ids, covered_ranges_by_shape, omitted_ranges, complete, reason } = c;
    let _: (&Vec<String>, &BTreeMap<String, Vec<SourceByteRange>>, &Vec<SourceByteRange>, &bool, &Option<String>) =
        (requested_shape_ids, covered_ranges_by_shape, omitted_ranges, complete, reason);
    f.identifiers.insert([at, &[Key("requestedShapeIds"), AnyIndex]].concat());
    f.map(at, "coveredRangesByShape");
    let sample = SourceByteRange::new(0, 0);
    byte_range(&sample, &[at, &[Key("coveredRangesByShape"), AnyKey, AnyIndex]].concat(), f);
    byte_range(&sample, &[at, &[Key("omittedRanges"), AnyIndex]].concat(), f);
    // A reason body is text here; this port parses two bodies as their own documents.
    f.texts(at, &["reason"]);
}
fn artifact_ref(a: &DerivationArtifactRef, at: &[Step], f: &mut Fields) {
    let DerivationArtifactRef { artifact_id, kind, contract_version, digest, byte_count, part_count } = a;
    let _: (&String, &String, &i64, &String, &i64, &i64) = (artifact_id, kind, contract_version, digest, byte_count, part_count);
    f.ids(at, &["artifactId", "kind", "digest"]);
    f.ints(at, &["contractVersion", "byteCount", "partCount"]);
}
fn envelope(r: &DerivationResult, f: &mut Fields) {
    let DerivationResult { result_id, result_digest, work_key, producer_device_id, package_id, provider_recipe_id,
        quality_profile_id, outcome, coverage: c, artifact_refs, created_at } = r;
    let _: (&String, &String, &String, &String, &String, &String, &DerivationOutcome, &Vec<DerivationArtifactRef>, &i64) =
        (result_id, result_digest, producer_device_id, package_id, provider_recipe_id, quality_profile_id, outcome,
            artifact_refs, created_at);
    f.ids(&[], &["resultId", "resultDigest", "producerDeviceId", "packageId", "providerRecipeId", "qualityProfileId", "outcome"]);
    f.ints(&[], &["createdAt"]);
    let WorkKey { source_revision, task_id, semantic_recipe_id, catalog_id, target_policy_revision } = work_key;
    let _: (&String, &String, &String, &String) = (task_id, semantic_recipe_id, catalog_id, target_policy_revision);
    f.ids(&[Key("workKey")], &["taskId", "semanticRecipeId", "catalogId", "targetPolicyRevision"]);
    let SourceRevision { estate_id, source_id, content_digest, context_revision } = source_revision;
    let _: (&String, &String, &String, &String) = (estate_id, source_id, content_digest, context_revision);
    f.ids(&[Key("workKey"), Key("sourceRevision")], &["estateId", "sourceId", "contentDigest", "contextRevision"]);
    artifact_ref(&DerivationArtifactRef { artifact_id: "a".into(), kind: "k".into(), contract_version: 1, digest: "d".into(),
        byte_count: 1, part_count: 1 }, &[Key("artifactRefs"), AnyIndex], f);
    coverage(c, &[Key("coverage")], f);
}
/// A received fact at `at`. This port reads facts from `serde_json::Value`
/// by name into `locus_kit::KGFact` (`received_kg_facts`), so that type's
/// fields, with their wire keys, are the fact's fields.
fn fact(k: &KGFact, at: &[Step], f: &mut Fields) {
    let KGFact { id, subject, predicate, object, source_drawer_id, added_by, foreign_source_key, foreign_record_id,
        evidence_quote, evidence_start, evidence_end, evidence_start_utf8_byte, evidence_end_utf8_byte, source_digest,
        extractor_provider_id, extractor_model_id, extractor_model_version, extraction_schema_version, search_projection,
        search_projection_version, adjective_bitmap, operational_bitmap, provenance_bitmap, template_bitmap, filed_at } = k;
    let _: [&String; 16] = [id, subject, predicate, object, source_drawer_id, added_by, foreign_source_key, foreign_record_id,
        evidence_quote, source_digest, extractor_provider_id, extractor_model_id, extractor_model_version,
        extraction_schema_version, search_projection, search_projection_version];
    let _: [&i64; 8] = [evidence_start, evidence_end, evidence_start_utf8_byte, evidence_end_utf8_byte, adjective_bitmap,
        operational_bitmap, provenance_bitmap, template_bitmap];
    // `filed_at` is Unix milliseconds here; on the wire `filedAt` is a real
    // number (reference-date seconds), not an integer.
    let _: &i64 = filed_at;
    f.nums(at, &["filedAt"]);
    f.ids(at, &["id", "sourceDrawerID", "addedBy", "foreignSourceKey", "foreignRecordID", "sourceDigest",
        "extractorProviderID", "extractorModelID", "extractorModelVersion", "extractionSchemaVersion", "searchProjectionVersion"]);
    f.texts(at, &["subject", "predicate", "object", "evidenceQuote", "searchProjection"]);
    f.ints(at, &["evidenceStart", "evidenceEnd", "evidenceStartUTF8Byte", "evidenceEndUTF8Byte", "adjectiveBitmap",
        "operationalBitmap", "provenanceBitmap", "templateBitmap"]);
}
fn span(s: &FactSourceSpan, at: &[Step], f: &mut Fields) {
    let FactSourceSpan { start, end, start_utf8_byte, end_utf8_byte } = s;
    let _: (&usize, &usize, &usize, &usize) = (start, end, start_utf8_byte, end_utf8_byte);
    f.ints(at, &["start", "end", "startUtf8Byte", "endUtf8Byte"]);
}
fn proof(p: &SourceAttributionProof, at: &[Step], f: &mut Fields) {
    let SourceAttributionProof { speaker, header_span, evidence_span, source_digest } = p;
    let _: (&String, &String) = (speaker, source_digest);
    f.texts(at, &["speaker"]);
    f.ids(at, &["sourceDigest"]);
    span(header_span, &[at, &[Key("headerSpan")]].concat(), f);
    span(evidence_span, &[at, &[Key("evidenceSpan")]].concat(), f);
}
fn payload(p: &FactTemplatePayload, at: &[Step], f: &mut Fields) {
    let FactTemplatePayload { template, variant, parent, fields, conversation_date, speaker, source_row_id,
        library_digest, bit, confidence, finder_confidence } = p;
    let _: (&String, &Option<String>, &String, &BTreeMap<String, String>, &Option<String>, &Option<String>, &String,
        &String, &Option<i64>, &Option<f64>, &Option<f64>) =
        (template, variant, parent, fields, conversation_date, speaker, source_row_id, library_digest, bit, confidence, finder_confidence);
    f.ids(at, &["template", "variant", "parent", "sourceRowID", "libraryDigest"]);
    f.texts(at, &["conversationDate", "speaker"]);
    f.map(at, "fields");
    f.texts.insert([at, &[Key("fields"), AnyKey]].concat());
    f.ints(at, &["bit"]);
    f.nums(at, &["confidence", "finder_confidence"]);
}
/// One canonical value at `at` (reached through `AnyKey`).
fn canonical_value(v: &CanonicalFactValue, at: &[Step], f: &mut Fields) {
    let CanonicalFactValue { template_payload, source_attribution_proof, catalog_id, catalog_digest, shape_id, predicate_id,
        value_type, normalized_value, temporal_precision, assertion_kind, polarity, modality, attribution, payload_version } = v;
    let _: (&String, &String, &String, &String, &String, &Option<String>, &u32) =
        (catalog_id, catalog_digest, shape_id, predicate_id, normalized_value, attribution, payload_version);
    let _: (&CanonicalFactValueType, &Option<CanonicalTemporalPrecision>, &FactAssertionKind, &CanonicalFactPolarity,
        &CanonicalFactModality) = (value_type, temporal_precision, assertion_kind, polarity, modality);
    let _: (&Option<FactTemplatePayload>, &Option<SourceAttributionProof>) = (template_payload, source_attribution_proof);
    f.ids(at, &["catalog_id", "catalog_digest", "shape_id", "predicate_id", "value_type", "temporal_precision",
        "assertion_kind", "polarity", "modality"]);
    f.texts(at, &["normalized_value", "attribution"]);
    f.ints(at, &["payload_version"]);
    let zero = FactSourceSpan { start: 0, end: 0, start_utf8_byte: 0, end_utf8_byte: 0 };
    proof(&SourceAttributionProof { speaker: "s".into(), header_span: zero.clone(), evidence_span: zero, source_digest: "d".into() },
        &[at, &[Key("sourceAttributionProof")]].concat(), f);
    payload(&FactTemplatePayload { template: "t".into(), variant: None, parent: "p".into(), fields: BTreeMap::new(),
        conversation_date: None, speaker: None, source_row_id: "r".into(), library_digest: "l".into(), bit: None,
        confidence: None, finder_confidence: None }, &[at, &[Key("template_payload")]].concat(), f);
}
fn lattice(r: &LatticeScoreResult, f: &mut Fields) {
    let LatticeScoreResult { source_revision, package_id, provider_recipe_id, catalog_id, policy_profile_id, scores,
        coverage, disposition } = r;
    let _: (&String, &String, &String, &String, &String, &Vec<LatticeScore>) =
        (source_revision, package_id, provider_recipe_id, catalog_id, policy_profile_id, scores);
    let _: &LatticeScoreDisposition = disposition;
    f.ids(&[], &["sourceRevision", "packageID", "providerRecipeID", "catalogID", "policyProfileID", "disposition"]);
    let LatticeScore { code, raw_score, score_kind } = &LatticeScore::new("c", 0.5, LatticeScoreKind::Sigmoid);
    let _: (&String, &f64, &LatticeScoreKind) = (code, raw_score, score_kind);
    f.nums(&[Key("scores"), AnyIndex], &["rawScore"]);
    f.ids(&[Key("scores"), AnyIndex], &["code", "scoreKind"]);
    let LatticeScoreCoverage { requested_labels, covered_label_ids, input_truncated } = coverage;
    let _: (&usize, &Vec<String>, &bool) = (requested_labels, covered_label_ids, input_truncated);
    f.ints(&[Key("coverage")], &["requestedLabels"]);
    f.identifiers.insert(vec![Key("coverage"), Key("coveredLabelIDs"), AnyIndex]);
}

fn fixture_case(kind: &str, name: &str) -> Vec<u8> {
    let f: serde_json::Value = serde_json::from_str(include_str!("../../../../Tests/Fixtures/adr032033/P14-duplicate-key-artifacts.json")).unwrap();
    f[kind].as_array().unwrap().iter().find(|c| c["name"] == name).unwrap()["text"].as_str().unwrap().as_bytes().to_vec()
}
fn sample_fact() -> KGFact { KGFact::new("fact".into(), "Ada".into(), "lives_in".into(), "Paris".into(), "source".into(), 0) }

#[test]
fn the_envelope_positions_are_complete() {
    let result: DerivationResult = from_slice(&fixture_case("accepted", "coveredRangesByShapeASCII")).unwrap();
    let mut f = Fields::default();
    envelope(&result, &mut f);
    f.assert_lists(Document::Envelope);
}

/// `ReceivedCanonicalFacts` is destructured in `derivation_receiver`, which
/// owns it: `canonical_values` is a position, and each value's positions
/// hang under it. Fact objects are `serde_json::Value`, read as `KGFact`.
#[test]
fn the_fact_and_canonical_facts_positions_are_complete() {
    let mut facts = Fields::default();
    fact(&sample_fact(), &[AnyIndex], &mut facts);
    facts.assert_lists(Document::Facts);
    let bytes = fixture_case("accepted", "canonicalValuesASCII");
    let (values, canonical) = crate::derivation_receiver::received_canonical_facts_fields(&bytes);
    let _: &Vec<serde_json::Value> = &values;
    let mut f = Fields::default();
    fact(&sample_fact(), &[Key("facts"), AnyIndex], &mut f);
    f.map(&[], "canonicalValues");
    canonical_value(canonical.values().next().unwrap(), &[Key("canonicalValues"), AnyKey], &mut f);
    f.assert_lists(Document::CanonicalFacts);
}

#[test]
fn the_lattice_and_reason_body_positions_are_complete() {
    let score = LatticeScoreResult { source_revision: "r".into(), package_id: "p".into(), provider_recipe_id: "q".into(),
        catalog_id: "c".into(), policy_profile_id: "o".into(), scores: vec![], disposition: LatticeScoreDisposition::Scored,
        coverage: LatticeScoreCoverage { requested_labels: 0, covered_label_ids: vec![], input_truncated: false } };
    let mut f = Fields::default();
    lattice(&score, &mut f);
    f.assert_lists(Document::LatticeScore);
    // (Option<String>, BTreeMap<String, DerivationCoverage>): element 0 is a
    // nested reason the local writer sets to null when there is none
    // (nullable text, on no list), element 1 a map whose values are
    // coverages.
    pinned::<(Option<String>, BTreeMap<String, DerivationCoverage>)>();
    let mut routing = Fields::default();
    routing.nullable_texts.insert(vec![Index(0)]);
    routing.dictionaries.insert(vec![Index(1)]);
    coverage(&DerivationCoverage::new(vec![], BTreeMap::new(), vec![], true, None), &[Index(1), AnyKey], &mut routing);
    routing.assert_lists(Document::RoutingSelections);
    // (String, Vec<String>, SourceByteRange): the catalog id, the template ids, the scope.
    pinned::<(String, Vec<String>, SourceByteRange)>();
    let mut selection = Fields::default();
    selection.identifiers.extend([vec![Index(0)], vec![Index(1), AnyIndex]]);
    byte_range(&SourceByteRange::new(0, 0), &[Index(2)], &mut selection);
    selection.assert_lists(Document::TemplateSelection);
}

/// Names a tuple document's exact element types: a change to them in its
/// `ReceivedDocument` impl fails to compile here.
fn pinned<T: ReceivedDocument>() {}
