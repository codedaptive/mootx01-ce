// codechi:test rit
//! `DrawerStore::fingerprint_bit_series`: its refusals and bucket-edge semantics.

use locus_kit::drawer_fingerprint::EstateFingerprintFamilies;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use substrate_types::fingerprint256::Fingerprint256;

use super::support::*;

// ---------------------------------------------------------------------------
// fingerprint_bit_series tests
// ---------------------------------------------------------------------------

/// Return the index (0–255) of the first set bit; returns 0 if all blocks are zero.
fn find_first_set_bit(fp: &Fingerprint256) -> usize {
    for b in 0..64usize {
        if (fp.block0 >> (b as u32)) & 1 != 0 {
            return b;
        }
    }
    for b in 0..64usize {
        if (fp.block1 >> (b as u32)) & 1 != 0 {
            return b + 64;
        }
    }
    for b in 0..64usize {
        if (fp.block2 >> (b as u32)) & 1 != 0 {
            return b + 128;
        }
    }
    for b in 0..64usize {
        if (fp.block3 >> (b as u32)) & 1 != 0 {
            return b + 192;
        }
    }
    0
}

/// Returns true when `bit` (0-based, block0 = bits 0–63) is set in `fp`.
fn is_bit_set(fp: &Fingerprint256, bit: usize) -> bool {
    match bit {
        0..=63 => (fp.block0 >> (bit as u32)) & 1 != 0,
        64..=127 => (fp.block1 >> ((bit - 64) as u32)) & 1 != 0,
        128..=191 => (fp.block2 >> ((bit - 128) as u32)) & 1 != 0,
        _ => (fp.block3 >> ((bit - 192) as u32)) & 1 != 0,
    }
}

#[test]
fn bit_series_zero_bucket_count_returns_empty() {
    let store = make_store();
    build_fixture(&store);

    let result = store
        .fingerprint_bit_series(0, 100, 0, EPOCH_NOW + 300_000)
        .unwrap();

    assert!(result.is_empty());
}

#[test]
fn bit_series_bit_256_returns_error() {
    let store = make_store();

    let err = store
        .fingerprint_bit_series(256, 100, 3, EPOCH_NOW + 300_000)
        .unwrap_err();

    assert!(matches!(err, LocusKitError::InvalidContent(_)));
}

#[test]
fn bit_series_zero_bucket_seconds_returns_error() {
    let store = make_store();

    let err = store
        .fingerprint_bit_series(0, 0, 3, EPOCH_NOW + 300_000)
        .unwrap_err();

    assert!(matches!(err, LocusKitError::InvalidContent(_)));
}

#[test]
fn bit_series_no_drawers_in_window_all_false() {
    let store = make_store();
    build_fixture(&store);

    // ending_at is 10 000 s (10_000_000 ms) before the fixture — no drawers in range.
    let result = store
        .fingerprint_bit_series(0, 100, 3, EPOCH_NOW - 10_000_000)
        .unwrap();

    assert_eq!(result, vec![false, false, false]);
}

#[test]
fn bit_series_bucket_edge_semantics() {
    // A capture exactly on a bucket edge belongs to the later (higher-time) bucket.
    //
    // 3 buckets × 100 s (100_000 ms), ending_at = EPOCH_NOW + 300_000 ms:
    //   bucket[0] = [EPOCH_NOW,          EPOCH_NOW+100_000)  → contains d1 only
    //   bucket[1] = [EPOCH_NOW+100_000,  EPOCH_NOW+200_000)  → contains d2 (edge → later bucket)
    //   bucket[2] = [EPOCH_NOW+200_000,  EPOCH_NOW+300_000]  → contains d3 (edge → later bucket)
    let store = make_store();
    let (d1, d2, d3) = build_fixture(&store);
    let families = EstateFingerprintFamilies::new(estate_uuid(&store));
    let fp1 = families.fingerprint(&d1);
    let fp2 = families.fingerprint(&d2);
    let fp3 = families.fingerprint(&d3);
    let ending_at = EPOCH_NOW + 300_000;

    // Query a bit set in d1 and verify per-bucket presence.
    let b1 = find_first_set_bit(&fp1);
    let series1 = store
        .fingerprint_bit_series(b1, 100, 3, ending_at)
        .unwrap();
    assert_eq!(series1.len(), 3);
    assert_eq!(series1[0], is_bit_set(&fp1, b1));
    assert_eq!(series1[1], is_bit_set(&fp2, b1));
    assert_eq!(series1[2], is_bit_set(&fp3, b1));

    // Query a bit set in d2 — must appear in bucket[1], not bucket[0].
    let b2 = find_first_set_bit(&fp2);
    let series2 = store
        .fingerprint_bit_series(b2, 100, 3, ending_at)
        .unwrap();
    assert_eq!(series2[0], is_bit_set(&fp1, b2));
    assert_eq!(series2[1], is_bit_set(&fp2, b2));
    assert_eq!(series2[2], is_bit_set(&fp3, b2));

    // Query a bit set in d3 — must appear in bucket[2].
    let b3 = find_first_set_bit(&fp3);
    let series3 = store
        .fingerprint_bit_series(b3, 100, 3, ending_at)
        .unwrap();
    assert_eq!(series3[0], is_bit_set(&fp1, b3));
    assert_eq!(series3[1], is_bit_set(&fp2, b3));
    assert_eq!(series3[2], is_bit_set(&fp3, b3));
}
