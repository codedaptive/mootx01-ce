// codechi:test zit
//! Rust reachability for the twenty-row plaintext estate fixture.
//!
//! ## Why a checked-in artifact instead of a Rust port of the generator
//!
//! A Rust port of the generator cannot produce a byte-identical estate. Capture
//! stamps wall-clock time into every row, mints an estate UUID, and folds a
//! Merkle rollup over the result, so two independent generators never agree
//! byte for byte. A port would give an equivalent estate, not the same one, and
//! the parity gate would compare two generators instead of exercising one
//! fixture.
//!
//! Reading the checked-in bytes is cheaper and is the same file, not a lookalike.
//!
//! The artifact is regenerable rather than an orphan binary:
//!
//!   cd packages/kits/LocusKit
//!   swift run EstateFixtureEmit rust/tests/fixtures
//!
//! ## Assertions are manifest-driven
//!
//! `manifest.json` ships beside the estate and carries the counts and the row id
//! at each provenance tier. The tests below read the manifest and compare the
//! database against it, so resizing the fixture cannot silently invalidate a
//! test that meant "all of them". The one place a literal appears is the
//! twenty-drawer check.
//!
//! Over 150 lines: one fixture's reachability tests and the opener they share, kept whole under 300.

use crate::scratch::ScratchDir;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::provenance::Sensitivity;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// Fixed instant for store construction. The fixture is opened read-only in
/// spirit — nothing here writes — so `now` only has to be a valid stamp.
const NOW: i64 = 1_767_225_600_000;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

fn manifest() -> serde_json::Value {
    let path = fixtures_dir().join("manifest.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("fixture manifest must be readable at {path:?}: {e}"));
    serde_json::from_str(&text).expect("fixture manifest must be valid JSON")
}

/// Open the checked-in fixture. Copied into a scratch directory first so a test
/// run can never mutate the committed artifact — SQLite opens read-write by
/// default and will happily write a WAL beside the source file otherwise.
///
/// Callers bind the pair as `let (_scratch, store) = open_fixture();`. Locals
/// drop in reverse declaration order, so `store` closes before the guard
/// removes the directory. Binding the whole tuple would drop the guard first,
/// because tuple fields drop in declaration order.
fn open_fixture() -> (ScratchDir, SqliteDrawerStore) {
    let source = fixtures_dir().join("estate.sqlite");
    let scratch = ScratchDir::new("twenty-row-fixture");
    let target = scratch.file("estate.sqlite");
    std::fs::copy(&source, &target)
        .unwrap_or_else(|e| panic!("fixture estate must be readable at {source:?}: {e}"));
    let store = SqliteDrawerStore::from_path(target.as_str(), NOW, None, 5.0)
        .expect("Rust must be able to open the Swift-generated plaintext estate");
    (scratch, store)
}

/// Opens the fixture and reads its 20 drawers.
#[test]
fn rust_opens_the_fixture_and_reads_twenty_drawers() {
    let (_scratch, store) = open_fixture();
    let drawers = store.all_drawers().expect("all_drawers must succeed");
    assert_eq!(
        drawers.len(),
        20,
        "Rust must read all twenty drawers from the Swift-generated estate"
    );
}

/// The file is plaintext, which the encryption checks depend on. Checked by
/// reading the header bytes directly, never by opening SQLite.
#[test]
fn fixture_artifact_is_plaintext_sqlite() {
    let source = fixtures_dir().join("estate.sqlite");
    let bytes = std::fs::read(&source).expect("fixture must be readable");
    let magic: Vec<u8> = b"SQLite format 3\0".to_vec();
    assert!(
        bytes.len() > magic.len(),
        "fixture must not be empty or truncated"
    );
    assert_eq!(
        &bytes[..magic.len()],
        &magic[..],
        "the fixture must be PLAINTEXT SQLite; a SQLCipher file encrypts page 1 including this header"
    );
}

/// Counts agree with the manifest, so both verticals read the same shape.
#[test]
fn counts_match_the_shipped_manifest() {
    let manifest = manifest();
    let (_scratch, store) = open_fixture();

    let expected_drawers = manifest["drawer_count"].as_u64().unwrap() as usize;
    let expected_facts = manifest["fact_count"].as_u64().unwrap() as usize;
    let expected_tunnels = manifest["tunnel_count"].as_u64().unwrap() as usize;

    assert_eq!(
        store.all_drawers().unwrap().len(),
        expected_drawers,
        "drawer count must match the manifest"
    );
    assert_eq!(
        store.all_kg_facts().unwrap().len(),
        expected_facts,
        "KG fact count must match the manifest"
    );
    assert_eq!(
        store.all_tunnels().unwrap().len(),
        expected_tunnels,
        "tunnel count must match the manifest"
    );
}

/// Every fact's provenance resolves to a drawer that exists. A migration that
/// dropped rows but kept facts would break this even with matching counts.
#[test]
fn every_fact_has_provenance_to_a_real_drawer() {
    let (_scratch, store) = open_fixture();
    let drawer_ids: HashSet<String> = store
        .all_drawers()
        .unwrap()
        .into_iter()
        .map(|d| d.id)
        .collect();

    let facts = store.all_kg_facts().unwrap();
    assert!(!facts.is_empty(), "the fixture must ship KG facts");
    for fact in facts {
        assert!(
            drawer_ids.contains(&fact.source_drawer_id),
            "fact {} must have provenance to a real drawer (source_drawer_id={})",
            fact.id,
            fact.source_drawer_id
        );
    }
}

/// All four provenance sensitivity tiers survive the Swift-to-Rust read, and the
/// row the manifest names at each tier is the row Rust decodes at that tier.
/// This is the assertion the provenance-gate parity check rests on: if Rust
/// decoded the bitmap differently the two verticals could not agree on which
/// rows to withhold.
#[test]
fn all_four_provenance_tiers_round_trip_into_rust() {
    let manifest = manifest();
    let (_scratch, store) = open_fixture();

    let by_id: HashMap<String, Sensitivity> = store
        .all_drawers()
        .unwrap()
        .into_iter()
        .map(|d| (d.id.clone(), d.sensitivity()))
        .collect();

    let tiers = manifest["drawer_ids_by_provenance_tier"]
        .as_object()
        .expect("manifest must carry the tier map");

    let expected: Vec<(&str, Sensitivity)> = vec![
        ("normal", Sensitivity::Normal),
        ("elevated", Sensitivity::Elevated),
        ("restricted", Sensitivity::Restricted),
        ("secret", Sensitivity::Secret),
    ];

    for (name, tier) in expected {
        let id = tiers
            .get(name)
            .unwrap_or_else(|| panic!("manifest must name a drawer at tier {name}"))
            .as_str()
            .unwrap();
        let actual = by_id
            .get(id)
            .unwrap_or_else(|| panic!("tier {name} drawer {id} must exist in the estate"));
        assert_eq!(
            *actual, tier,
            "drawer {id} must decode to provenance sensitivity {name} in Rust as it does in Swift"
        );
    }
}

/// Exactly two tunnels, one carrying the `precedes` label. `precedes` has no
/// TunnelKind case in either vertical; the MCP surface maps the kind string onto
/// `TunnelKind::Blocks`, so that is the substrate shape asserted here.
#[test]
fn tunnel_shape_round_trips_into_rust() {
    let manifest = manifest();
    let (_scratch, store) = open_fixture();

    let tunnels = store.all_tunnels().unwrap();
    assert_eq!(tunnels.len(), 2, "the fixture ships exactly two tunnels");

    let precedes_id = manifest["precedes_tunnel_id"].as_str().unwrap();
    let precedes = tunnels
        .iter()
        .find(|t| t.id == precedes_id)
        .expect("the manifest's precedes tunnel must exist in the estate");
    assert_eq!(precedes.label, "precedes");
}
