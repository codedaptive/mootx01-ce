// codechi:test rit
//! `DrawerStore::fingerprints_captured_in` over the three-row fixture.

use locus_kit::drawer_fingerprint::EstateFingerprintFamilies;
use locus_kit::drawer_store::DrawerStore;
use substrate_types::fingerprint256::Fingerprint256;

use super::support::*;

// ---------------------------------------------------------------------------
// fingerprints_captured_in tests
// ---------------------------------------------------------------------------

#[test]
fn fingerprints_captured_full_window_returns_3() {
    let store = make_store();
    let (d1, d2, d3) = build_fixture(&store);

    let result = store
        .fingerprints_captured_in(EPOCH_NOW, EPOCH_NOW + 200_000)
        .unwrap();

    assert_eq!(result.len(), 3);

    // Results are in ascending id (string lexicographic) order, as `ORDER BY id ASC` gives.
    let families = EstateFingerprintFamilies::new(estate_uuid(&store));
    let fp1 = families.fingerprint(&d1);
    let fp2 = families.fingerprint(&d2);
    let fp3 = families.fingerprint(&d3);

    // Verify the set of returned fingerprints matches expectations.
    let expected: std::collections::HashSet<[u64; 4]> = [
        [fp1.block0, fp1.block1, fp1.block2, fp1.block3],
        [fp2.block0, fp2.block1, fp2.block2, fp2.block3],
        [fp3.block0, fp3.block1, fp3.block2, fp3.block3],
    ]
    .into();
    let actual: std::collections::HashSet<[u64; 4]> = result
        .iter()
        .map(|fp| [fp.block0, fp.block1, fp.block2, fp.block3])
        .collect();
    assert_eq!(actual, expected);

    // Verify ordering: results sorted by id string, same as SQL ORDER BY id ASC.
    let mut drawers_sorted = vec![&d1, &d2, &d3];
    drawers_sorted.sort_by(|a, b| a.id.cmp(&b.id));
    let expected_in_order: Vec<Fingerprint256> =
        drawers_sorted.iter().map(|d| families.fingerprint(d)).collect();
    assert_eq!(result, expected_in_order);
}

#[test]
fn fingerprints_captured_narrow_window_returns_2() {
    let store = make_store();
    build_fixture(&store);

    let result = store
        .fingerprints_captured_in(EPOCH_NOW, EPOCH_NOW + 100_000)
        .unwrap();

    assert_eq!(result.len(), 2);
}

#[test]
fn fingerprints_captured_single_point_returns_1() {
    let store = make_store();
    let (_, d2, _) = build_fixture(&store);

    let result = store
        .fingerprints_captured_in(EPOCH_NOW + 100_000, EPOCH_NOW + 100_000)
        .unwrap();

    assert_eq!(result.len(), 1);
    let families = EstateFingerprintFamilies::new(estate_uuid(&store));
    assert_eq!(result[0], families.fingerprint(&d2));
}

#[test]
fn fingerprints_captured_empty_window_returns_empty() {
    let store = make_store();
    build_fixture(&store);

    let result = store
        .fingerprints_captured_in(EPOCH_NOW - 1_000_000, EPOCH_NOW - 1_000)
        .unwrap();

    assert!(result.is_empty());
}
