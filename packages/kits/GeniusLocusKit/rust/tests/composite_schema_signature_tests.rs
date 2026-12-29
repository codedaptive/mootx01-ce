// codechi:test rit

use genius_locus_kit::hydration::{composite_schema, replication_schema};
use persistence_kit::layout_signature::layout_signature_text;
use std::path::PathBuf;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Fixtures/composite_schema_signature.txt")
}

#[test]
fn composite_version_is_sum_of_live_component_versions() {
    let composite = composite_schema();
    let expected = locus_kit::schema::schema().version
        + synapsekit::VectorStore::schema_declaration().version
        + synapsekit::VectorRepresentationClaims::schema_declaration().version
        + corpus_kit::attached_declaration().version
        + genius_locus_kit::estate_format::EstateFormatStore::schema_declaration().version
        + 1
        + genius_locus_kit::matrix::MatrixRecordStore::schema_declaration().version
        + genius_locus_kit::derivations::DerivationStore::schema_declaration().version
        + locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration().version
        + corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration().version
        + locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration().version
        + genius_locus_kit::preferred_worker::PreferredWorkerStore::schema_declaration().version;
    assert_eq!(composite.version, expected);
    assert_eq!(replication_schema().version, expected);
}

#[test]
fn opened_composite_owns_no_tables() {
    let composite = composite_schema();
    assert_eq!(composite.kit_id, "GeniusLocusKit");
    assert!(composite.tables.is_empty());
    assert!(composite.indices.is_empty());
    assert!(composite.migrations.is_empty());
}

#[test]
fn composite_table_names_are_unique() {
    let composite = replication_schema();
    let mut names: Vec<&str> = composite.tables.iter().map(|t| t.name.as_str()).collect();
    let total = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), total, "duplicate table in composite schema");
}

#[test]
fn composite_signature_matches_frozen_cross_port_fixture() {
    let actual = layout_signature_text(&replication_schema());
    if std::env::var("MOOT_REGEN_COMPOSITE_FIXTURE").as_deref() == Ok("1") {
        std::fs::write(fixture_path(), &actual).expect("write fixture");
    }
    let expected = std::fs::read_to_string(fixture_path())
        .expect("read Tests/Fixtures/composite_schema_signature.txt");
    assert_eq!(
        actual, expected,
        "composite layout signature diverged from the frozen fixture — if this \
         change is deliberate, regenerate the fixture in both ports"
    );
}
