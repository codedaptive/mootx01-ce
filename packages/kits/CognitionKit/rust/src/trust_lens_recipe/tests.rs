// codechi:test rit
use super::*;
use genius_locus_kit::EstateCoordinator;
use locus_kit::provenance::SourceType;
use std::collections::HashSet;
use std::sync::Arc;

use locus_kit::estate_types::OwnerCredentials;
use super::support::{NOW, capture, coord_with_parent, empty_names, unconfirmed};

// CK-TR-1: over a real estate, canonical memories rank ahead of derived ones,
// and the grounded context is non-empty.
#[test]
fn ck_tr1_canonical_outranks_derived() {
    let (coord, h) = coord_with_parent();
    let c1 = capture(&coord, &h, "canonical-a", SourceType::Canonical);
    let c2 = capture(&coord, &h, "canonical-b", SourceType::Canonical);
    let _d1 = capture(&coord, &h, "derived-a", SourceType::Derived);
    let _d2 = capture(&coord, &h, "derived-b", SourceType::Derived);

    let out = run_trust_grounded_synthesis(&coord, &h, unconfirmed(), None, NOW, &empty_names()).expect("trust");
    assert_eq!(out.ranked_ids.len(), 4);
    let top2: HashSet<&String> = out.ranked_ids[0..2].iter().collect();
    assert!(
        top2.contains(&c1) && top2.contains(&c2),
        "canonical memories rank first"
    );
    assert_eq!(out.high_trust_count, 2, "two canonical = two high-trust");
    assert!(
        !out.context.summary.is_empty(),
        "a grounded document is produced"
    );
}

// CK-TR-2: an empty estate yields an empty ranking and zero high-trust —
// guarded, no panic.
#[test]
fn ck_tr2_empty_estate_guarded() {
    let (coord, h) = coord_with_parent();
    let out = run_trust_grounded_synthesis(&coord, &h, unconfirmed(), None, NOW, &empty_names()).expect("trust");
    assert!(out.ranked_ids.is_empty());
    assert_eq!(out.high_trust_count, 0);
}

// CK-TR-4: SQLite-backed estate. This exercises the .full hydration override
// against blob-gated storage. InMemory returns content whatever the hydration
// level, so it would hide a missing override. SQLite honours LOCUSKIT_SPEC § 5 B-12:
// .structured recall returns content == "" for every drawer. Without the
// override, synthesize builds an empty-pattern context.
//
// Setup: two Canonical drawers with prose and one Derived drawer. The frame is
// .structured at the call site, and the function upgrades it to .full.
#[test]
fn ck_tr4_sqlite_synthesis_non_empty() {
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
    use std::collections::HashSet;

    let path = std::env::temp_dir().join(format!(
        "cognitionkit-trustlens-test-{}.sqlite",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos()
    ));
    let path_str = path.to_string_lossy().to_string();

    let store: Arc<dyn DrawerStore> = Arc::new(
        SqliteDrawerStore::from_path(&path_str, NOW, None, 5.0)
            .expect("SqliteDrawerStore::from_path"),
    );
    let mut coord = EstateCoordinator::new();
    let h = coord
        .open(store, OwnerCredentials::new("trust-lens-sqlite-test"), 0, 100)
        .unwrap();

    let c1 = capture(
        &coord,
        &h,
        "the substrate is local-first; sync is optional via ConvergenceKit",
        SourceType::Canonical,
    );
    let c2 = capture(
        &coord,
        &h,
        "vector storage uses sqlite-vec; embeddings live in SynapseKit",
        SourceType::Canonical,
    );
    let _d1 = capture(
        &coord,
        &h,
        "observed pattern: recall latency increases with drawer count",
        SourceType::Derived,
    );

    let out =
        run_trust_grounded_synthesis(&coord, &h, unconfirmed(), None, NOW, &empty_names()).expect("trust");

    assert_eq!(out.ranked_ids.len(), 3, "all three SQLite-backed drawers must be ranked");

    assert_eq!(out.high_trust_count, 2, "two canonical drawers must register as high-trust");

    let top2: HashSet<&String> = out.ranked_ids[0..2].iter().collect();
    assert!(
        top2.contains(&c1) && top2.contains(&c2),
        "canonical drawers must rank ahead of the derived drawer; got {:?}",
        out.ranked_ids
    );

    // The summary is non-empty only if .full hydration reached SQLite-backed
    // content. Under .structured, every drawer's content is empty and the summary
    // is an empty pattern. This assertion fails when the .full override is absent.
    assert!(
        !out.context.summary.is_empty(),
        "context summary must be non-empty; empty = .structured hydration bug (H-BROKEN)"
    );

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}-wal", path_str));
    let _ = std::fs::remove_file(format!("{}-shm", path_str));
}
