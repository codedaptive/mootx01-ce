// codechi:test zit
//! The S-241 conflict-proposal digests. Test names are the Swift port's
//! (`ProposalDigestConformanceTests.swift`), so the twins pair by name (R-14). The
//! digest cases are the shared vector `../Tests/Conformance/conflict_proposal_v1.json`:
//! each carries expected hashes computed independently of this crate, and every case
//! is asserted. The digest helper is infallible and hashes integer timestamps without
//! validating their domain. The Swift helper's unsupported-timestamp check is instead
//! twinned at the Rust filer's validation boundary in
//! `s241_legacy_regression_tests::validation::legacy_unsupported_timestamp_is_invalid_content`.
//! Over 150 lines: one symbol's tests (the conflict-proposal digest) and the vector decoding they share, kept whole under 300.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::conflict_proposal_digests;
use serde::Deserialize;
use uuid::Uuid;

const RENEWAL: &str = "tier2:negation_asymmetry@1";
const LINEAGE: &str = "00000000-0000-4000-8000-00000000d0d0";

#[derive(Deserialize)]
struct Vector {
    version: u32,
    digest_cases: Vec<DigestCase>,
}

#[derive(Deserialize)]
struct DigestCase {
    name: String,
    source: DrawerJson,
    target: DrawerJson,
    tier: u8,
    renewal_identity: String,
    source_digest: String,
    evidence_digest: String,
}

/// A drawer as the vector writes it: numeric fields are decimal strings, and the
/// subject and tombstone are nullable.
#[derive(Deserialize)]
struct DrawerJson {
    id: String,
    parent_node_id: String,
    content: String,
    subject: Option<String>,
    added_by: String,
    event_time_ms: String,
    filed_at_ms: String,
    adjective_bitmap: String,
    operational_bitmap: String,
    tombstoned_at_ms: Option<String>,
}

fn decimal(text: &str, field: &str) -> i64 {
    text.parse().unwrap_or_else(|_| panic!("{field}: {text:?} is not a decimal i64"))
}

fn vector_drawer(json: &DrawerJson) -> Drawer {
    let filed_at = decimal(&json.filed_at_ms, "filed_at_ms");
    let mut drawer = Drawer::new(
        json.id.clone(),
        json.content.clone(),
        json.parent_node_id.clone(),
        json.added_by.clone(),
        filed_at,
        "conformance",
    );
    drawer.subject = json.subject.clone();
    drawer.event_time = decimal(&json.event_time_ms, "event_time_ms");
    drawer.adjective_bitmap = decimal(&json.adjective_bitmap, "adjective_bitmap");
    drawer.operational_bitmap = decimal(&json.operational_bitmap, "operational_bitmap");
    drawer.tombstoned_at = json.tombstoned_at_ms.as_deref().map(|text| decimal(text, "tombstoned_at_ms"));
    drawer
}

/// The reference source: the drawer the Swift suite builds by default.
fn source() -> Drawer {
    let mut drawer = Drawer::new("d-ref-source", "The flag is on.", "parent-ref", "vector", 1_700_000_000_001, "m");
    drawer.event_time = 1_700_000_000_000;
    drawer.lineage_id = Uuid::parse_str(LINEAGE).unwrap();
    drawer
}

/// The reference target, with an empty subject.
fn target() -> Drawer {
    let mut drawer = Drawer::new(
        "bbbbbbbb-0000-4000-8000-000000000002",
        "The flag is not on.",
        "parent-ref",
        "vector",
        1_700_000_000_001,
        "m",
    );
    drawer.event_time = 1_700_000_000_000;
    drawer.subject = Some(String::new());
    drawer
}

fn digests(source: &Drawer) -> (String, String) {
    conflict_proposal_digests(source, &target(), 2, RENEWAL)
}

#[test]
fn digest_vectors_match_shared_file() {
    let vector: Vector = serde_json::from_str(include_str!("../../Tests/Conformance/conflict_proposal_v1.json"))
        .expect("shared conflict-proposal vector");
    assert_eq!(vector.version, 1, "the vector format version");
    assert!(!vector.digest_cases.is_empty(), "the vector carries digest cases");
    let mut failures = Vec::new();
    for case in &vector.digest_cases {
        let (source, target) = (vector_drawer(&case.source), vector_drawer(&case.target));
        let (source_digest, evidence_digest) = conflict_proposal_digests(&source, &target, case.tier, &case.renewal_identity);
        if source_digest != case.source_digest {
            failures.push(format!("{}: source digest {source_digest}, expected {}", case.name, case.source_digest));
        }
        if evidence_digest != case.evidence_digest {
            failures.push(format!("{}: evidence digest {evidence_digest}, expected {}", case.name, case.evidence_digest));
        }
    }
    assert!(failures.is_empty(), "shared digest vector mismatches:\n{}", failures.join("\n"));
}

#[test]
fn digest_is_lowercase_hex_sha256() {
    let (source_digest, evidence_digest) = digests(&source());
    for value in [source_digest, evidence_digest] {
        assert_eq!(value.len(), 64, "a SHA-256 digest is 64 characters");
        assert!(value.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')), "the digest is lowercase hex: {value}");
    }
}

/// Every field in the digest's material changes the source digest and the evidence
/// digest. The id is covered with its case kept.
#[test]
fn digest_changes_when_a_covered_field_changes() {
    let baseline = digests(&source());
    let variants: [(&str, fn(&mut Drawer)); 10] = [
        ("id case", |d| d.id = "D-REF-SOURCE".to_owned()),
        ("content", |d| d.content = "The flag is off.".to_owned()),
        ("parent_node_id", |d| d.parent_node_id = "parent-other".to_owned()),
        ("subject", |d| d.subject = Some("a subject".to_owned())),
        ("added_by", |d| d.added_by = "someone".to_owned()),
        ("event_time", |d| d.event_time = 1_700_000_000_002),
        ("filed_at", |d| d.filed_at = 1_700_000_000_002),
        ("adjective_bitmap", |d| d.adjective_bitmap = 1 << 48),
        ("operational_bitmap", |d| d.operational_bitmap = 1 << 50),
        ("tombstoned_at", |d| d.tombstoned_at = Some(1_700_000_000_005)),
    ];
    let mut failures = Vec::new();
    for (field, change) in variants {
        let mut changed = source();
        change(&mut changed);
        let computed = digests(&changed);
        if computed.0 == baseline.0 {
            failures.push(format!("{field} is in the material: the source digest must change"));
        }
        if computed.1 == baseline.1 {
            failures.push(format!("{field} reaches the evidence digest: it must change"));
        }
    }
    assert!(failures.is_empty(), "covered-field digest mismatches:\n{}", failures.join("\n"));
}

/// Fields outside the enumerated material leave both digests as they were. The
/// provenance, lineage, metadata, lattice, facts, subject pipeline and embedding fields
/// are not covered, and the SPEC states it.
#[test]
fn digest_ignores_fields_outside_the_material() {
    let baseline = digests(&source());
    let variants: [(&str, fn(&mut Drawer)); 12] = [
        ("embedding_model_id", |d| d.embedding_model_id = "other-model".to_owned()),
        ("provenance", |d| d.provenance = 1 << 4),
        ("lineage_id", |d| d.lineage_id = Uuid::new_v4()),
        ("udc_code", |d| d.udc_code = "999".to_owned()),
        ("udc_facets", |d| d.udc_facets = Some("facet".to_owned())),
        ("wikidata_qid", |d| d.wikidata_qid = Some("Q42".to_owned())),
        ("source_file", |d| d.source_file = Some("notes.md".to_owned())),
        ("chunk_index", |d| d.chunk_index = Some(4)),
        ("removed_by_batch", |d| d.removed_by_batch = Some("batch-7".to_owned())),
        ("ssc_facts", |d| d.ssc_facts = Some("{}".to_owned())),
        ("subject_pipeline_version", |d| d.subject_pipeline_version = Some("pipeline-2".to_owned())),
        ("subject_at", |d| d.subject_at = Some(1_700_000_000_003)),
    ];
    let mut failures = Vec::new();
    for (field, change) in variants {
        let mut changed = source();
        change(&mut changed);
        let computed = digests(&changed);
        if computed != baseline {
            failures.push(format!("{field} is not covered: both digests must stay"));
        }
    }
    assert!(failures.is_empty(), "uncovered-field digest mismatches:\n{}", failures.join("\n"));
}

/// A nil subject and an empty subject are the same material.
#[test]
fn digest_treats_nil_subject_as_empty() {
    let mut as_nil = source();
    as_nil.subject = None;
    let mut as_empty = source();
    as_empty.subject = Some(String::new());
    assert_eq!(digests(&as_nil), digests(&as_empty));
}
