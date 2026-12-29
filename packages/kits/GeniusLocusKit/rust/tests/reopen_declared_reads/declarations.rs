// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::coordinator::EstateKind;

use crate::scratch::ScratchDir;

use super::support::{assert_nothing_refused, db, models, open, provision_and_close, reopened, NOW};

/// The GLK-owned tables every source store carries (provision opens each).
const SOURCE_STORE_TABLES: [&str; 9] = [
    "model_provider_registrations", "derivation_work_claims", "derivation_results",
    "derivation_result_parts", "derivation_acceptance", "fact_derivation_bindings",
    "corpus_wing_lexicon_payload", "kg_fact_canonical_values", "estate_preferences",
];

#[test]
fn a_reopened_locus_only_or_corpus_only_estate_declares_every_source_store_table() {
    for kind in [EstateKind::LocusOnly, EstateKind::CorpusOnly] {
        let scratch = ScratchDir::new("reopen-kind");
        let path = db(&scratch);
        provision_and_close(kind, &path, |_, _| {});
        let (wrapper, storage) = reopened(&path);
        let (mut coord, handle) = open(&storage, false);
        coord.wire_substores(&handle, kind, Arc::clone(&storage), models(), NOW).expect("wire");
        for table in SOURCE_STORE_TABLES {
            assert!(wrapper.ledger.is_declared(table), "{table} is not declared after a {kind:?} reopen");
            storage.row_store().count(table, None).expect("declared read");
        }
        assert_nothing_refused(&wrapper);
    }
}

#[test]
// slow: each of the three estate kinds is provisioned, closed and reopened on a fresh refusing SQLite wrapper to check per-instance declarations.
fn open_alone_declares_the_format_and_derivation_tables_locus_kit_reads_for_every_kind() {
    // GLK's acceptance source reads `glk_estate_format` and
    // `derivation_acceptance` for LocusKit's fact readers, through the same
    // storage (FactDerivationBindingStore), and cannot declare them, so the
    // storage GLK hands LocusKit has them declared once open returns, before
    // any wiring or stamp read.
    for kind in [EstateKind::Glk, EstateKind::LocusOnly, EstateKind::CorpusOnly] {
        let scratch = ScratchDir::new("reopen-locus-reads");
        let path = db(&scratch);
        provision_and_close(kind, &path, |_, _| {});
        let (wrapper, storage) = reopened(&path);
        let (_coord, _handle) = open(&storage, false);
        for table in ["glk_estate_format", "derivation_acceptance"] {
            assert!(wrapper.ledger.is_declared(table), "{table} is not declared after a {kind:?} open");
            storage.row_store().count(table, None).expect("declared read");
        }
        assert!(locus_kit::fact_derivation_binding::FactDerivationBindingStore::has_protocol_schema(storage.as_ref())
            .expect("protocol probe"));
        assert_nothing_refused(&wrapper);
    }
}

#[test]
fn a_frozen_read_only_glk_open_registers_the_composite_and_reads_nothing_undeclared() {
    let scratch = ScratchDir::new("reopen-frozen");
    let path = db(&scratch);
    provision_and_close(EstateKind::Glk, &path, |_, _| {});
    let (wrapper, storage) = reopened(&path);
    let (mut coord, handle) = open(&storage, true);
    coord.wire_glk_substores_readonly(&handle, Arc::clone(&storage), models(), NOW).expect("frozen wire");
    for table in genius_locus_kit::hydration::replication_schema().tables {
        assert!(wrapper.ledger.is_declared(&table.name), "{} is not declared after a frozen open", table.name);
    }
    assert_nothing_refused(&wrapper);
}
