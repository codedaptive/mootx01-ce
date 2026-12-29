// codechi:test rit
//! EngramLib Rust integration tests. Engrams are built with the substrate's
//! constructors through the `Engram` alias (`Engram::new`, `Engram::ZERO`);
//! EngramLib wraps neither. The tests cover Hamming distance (single and
//! batch), top-K and single-nearest retrieval, radius search, set and pair
//! union, `Match` ordering, `Session` equivalence for every session operation,
//! Jaccard similarity (batch against the substrate's per-pair function), and
//! the chest placement key (vectors, permutation bijection, hex round trip and
//! its rejection cases, deal and range lookup including below and in a gap).

use engram_lib::{Engram, EngramLib, Match};

/// Test-local convenience. Saves the `Engram::` prefix in the
/// dense fixture lines below; not exported from the crate.
fn e(b0: u64, b1: u64, b2: u64, b3: u64) -> Engram {
    Engram::new(b0, b1, b2, b3)
}

#[test]
fn distance_identical() {
    let a = e(0xDEAD, 0xBEEF, 0xCAFE, 0xBABE);
    assert_eq!(EngramLib::distance(&a, &a), 0);
}

#[test]
fn distance_inverse() {
    let a = Engram::ZERO;
    let b = e(u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    assert_eq!(EngramLib::distance(&a, &b), 256);
}

#[test]
fn distance_known() {
    let a = e(0, 0, 0, 0);
    let b = e(0b1011, 0, 0, 0);
    assert_eq!(EngramLib::distance(&a, &b), 3);
}

#[test]
fn distances_empty() {
    let probe = Engram::ZERO;
    assert!(EngramLib::distances(&probe, &[]).is_empty());
}

#[test]
fn distances_batch_matches_pair() {
    let probe = e(0xAAAA_AAAA, 0, 0, 0);
    let estate: Vec<Engram> = (0..10u64)
        .map(|i| e(i.wrapping_mul(0xDEAD), i, 0, 0))
        .collect();
    let batch = EngramLib::distances(&probe, &estate);
    for i in 0..estate.len() {
        assert_eq!(batch[i], EngramLib::distance(&probe, &estate[i]));
    }
}

#[test]
fn find_nearest_empty() {
    let probe = Engram::ZERO;
    assert!(EngramLib::find_nearest(&probe, &[], 5).is_empty());
}

#[test]
fn find_nearest_k_zero() {
    let probe = Engram::ZERO;
    let estate = vec![e(1, 0, 0, 0)];
    assert!(EngramLib::find_nearest(&probe, &estate, 0).is_empty());
}

#[test]
fn find_nearest_k_greater_than_n() {
    let probe = Engram::ZERO;
    let estate = vec![e(1, 0, 0, 0), e(3, 0, 0, 0)];
    let r = EngramLib::find_nearest(&probe, &estate, 10);
    assert_eq!(r, vec![Match { index: 0, distance: 1 }, Match { index: 1, distance: 2 }]);
}

#[test]
fn find_nearest_ordering() {
    let probe = Engram::ZERO;
    let estate = vec![
        e(0b1111, 0, 0, 0),
        e(0b1,    0, 0, 0),
        e(0b111,  0, 0, 0),
        e(0b11,   0, 0, 0),
    ];
    let r = EngramLib::find_nearest(&probe, &estate, 3);
    assert_eq!(r.iter().map(|m| m.index).collect::<Vec<_>>(), vec![1, 3, 2]);
    assert_eq!(r.iter().map(|m| m.distance).collect::<Vec<_>>(), vec![1, 2, 3]);
}

#[test]
fn find_nearest_tie_break() {
    let probe = Engram::ZERO;
    let estate = vec![
        e(0b1,   0, 0, 0),
        e(0b10,  0, 0, 0),
        e(0b100, 0, 0, 0),
    ];
    let r = EngramLib::find_nearest(&probe, &estate, 3);
    assert_eq!(r.iter().map(|m| m.index).collect::<Vec<_>>(), vec![0, 1, 2]);
}

#[test]
fn find_nearest_one() {
    let probe = Engram::ZERO;
    let estate = vec![e(0b111, 0, 0, 0), e(0b1, 0, 0, 0)];
    let m = EngramLib::find_nearest_one(&probe, &estate).unwrap();
    assert_eq!(m.index, 1);
    assert_eq!(m.distance, 1);
}

#[test]
fn find_nearest_one_empty() {
    assert!(EngramLib::find_nearest_one(&Engram::ZERO, &[]).is_none());
}

#[test]
fn find_within() {
    let probe = Engram::ZERO;
    let estate = vec![
        e(0b1,    0, 0, 0),
        e(0b1111, 0, 0, 0),
        e(0b11,   0, 0, 0),
    ];
    let r = EngramLib::find_within(&probe, &estate, 2);
    assert_eq!(r.iter().map(|m| m.index).collect::<Vec<_>>(), vec![0, 2]);
    assert_eq!(r.iter().map(|m| m.distance).collect::<Vec<_>>(), vec![1, 2]);
}

#[test]
fn find_within_empty() {
    assert!(EngramLib::find_within(&Engram::ZERO, &[], 10).is_empty());
}

#[test]
fn find_within_tie_break() {
    let estate = vec![
        e(0b1111, 0, 0, 0),
        e(0b10, 0, 0, 0),
        e(0b1, 0, 0, 0),
        e(0b100, 0, 0, 0),
        e(0b11, 0, 0, 0),
    ];
    let r = EngramLib::find_within(&Engram::ZERO, &estate, 2);
    assert_eq!(r.iter().map(|m| m.index).collect::<Vec<_>>(), vec![1, 2, 3, 4]);
    assert_eq!(r.iter().map(|m| m.distance).collect::<Vec<_>>(), vec![1, 1, 1, 2]);
}

#[test]
fn union_empty() {
    assert_eq!(EngramLib::union(&[]), Engram::ZERO);
}

#[test]
fn union_two() {
    let a = e(0b1010, 0, 0, 0);
    let b = e(0b0101, 0, 0, 0);
    assert_eq!(EngramLib::union_pair(&a, &b).block0, 0b1111);
    // Distinct bits in every block, so a block the OR drops or mixes up fails here.
    let a = e(1, 2, 4, 8);
    let b = e(16, 32, 64, 128);
    let u = EngramLib::union_pair(&a, &b);
    assert_eq!((u.block0, u.block1, u.block2, u.block3), (17, 34, 68, 136));
}

#[test]
fn union_many() {
    let fps = vec![
        e(0b0001, 0, 0, 0),
        e(0b0010, 0, 0, 0),
        e(0b0100, 0, 0, 0),
        e(0b1000, 0, 0, 0),
    ];
    assert_eq!(EngramLib::union(&fps).block0, 0b1111);
}

#[test]
fn session_matches_stateless() {
    let probe = e(0xDEAD_BEEF, 0, 0, 0);
    let estate: Vec<Engram> = (0..100u64)
        .map(|i| e(i.wrapping_mul(0xABCD), i, 0, 0))
        .collect();
    let stateless = EngramLib::find_nearest(&probe, &estate, 10);
    let session = EngramLib::session();
    let stateful = session.find_nearest(&probe, &estate, 10);
    assert_eq!(stateless, stateful);
}

#[test]
fn session_equals_static_for_every_operation() {
    let probe = Engram::ZERO;
    let estate: Vec<Engram> = (0..20u64).map(|i| e(i, i % 2, 0, 0)).collect();
    let session = EngramLib::session();

    for (a, b) in [(&probe, &estate[0]), (&probe, &estate[3]), (&estate[7], &estate[18])] {
        assert_eq!(session.distance(a, b), EngramLib::distance(a, b));
    }
    assert_eq!(session.distances(&probe, &estate), EngramLib::distances(&probe, &estate));
    assert_eq!(session.distances(&probe, &[]), EngramLib::distances(&probe, &[]));
    assert_eq!(session.find_nearest(&probe, &estate, 10), EngramLib::find_nearest(&probe, &estate, 10));
    assert_eq!(session.find_within(&probe, &estate, 2), EngramLib::find_within(&probe, &estate, 2));
    assert_eq!(session.union(&estate), EngramLib::union(&estate));
    assert_eq!(session.union(&[]), EngramLib::union(&[]));
}

#[test]
fn match_ordering() {
    let m1 = Match { index: 5, distance: 3 };
    let m2 = Match { index: 1, distance: 3 };
    let m3 = Match { index: 0, distance: 2 };
    assert!(m3 < m2);
    assert!(m2 < m1);
    let mut v = vec![m1, m2, m3];
    v.sort();
    assert_eq!(v.iter().map(|m| m.index).collect::<Vec<_>>(), vec![0, 1, 5]);
}

// ── Jaccard similarity: EngramLib batch against the substrate's pair function ──

use substrate_types::jaccard;

#[test]
fn jaccard_identical_is_one() {
    let a = e(0b1011, 0, 0, u64::MAX);
    assert_eq!(EngramLib::jaccard_similarities(&a, &[a]), vec![1.0]);
}

#[test]
fn jaccard_disjoint_is_zero() {
    let a = e(0b1011, 0, 0, 0);
    let b = e(0b0100, 0, 1, 0);
    assert_eq!(EngramLib::jaccard_similarities(&a, &[b]), vec![0.0]);
}

#[test]
fn jaccard_partial_overlap_is_one_third() {
    // Shared bit 1; union is bits 0, 1, 2, so 1 / 3.
    let x = e(0b011, 0, 0, 0);
    let y = e(0b110, 0, 0, 0);
    assert_eq!(EngramLib::jaccard_similarities(&x, &[y]), vec![1.0 / 3.0]);
}

#[test]
fn jaccard_both_empty_is_zero() {
    // An empty union scores 0.0, not 1.0 (substrate_types::jaccard convention).
    assert_eq!(EngramLib::jaccard_similarities(&Engram::ZERO, &[Engram::ZERO]), vec![0.0]);
}

#[test]
fn jaccard_empty_candidates_is_empty() {
    assert!(EngramLib::jaccard_similarities(&Engram::ZERO, &[]).is_empty());
}

#[test]
fn jaccard_follows_candidate_order() {
    let x = e(0b011, 0, 0, 0);
    let y = e(0b110, 0, 0, 0);
    let disjoint = e(0b1000, 0, 0, 0);
    assert_eq!(
        EngramLib::jaccard_similarities(&x, &[x, disjoint, y]),
        vec![1.0, 0.0, 1.0 / 3.0]
    );
}

#[test]
fn jaccard_batch_matches_pairwise_substrate() {
    let probe = e(0xDEAD_BEEF, 0x0123_4567_89AB_CDEF, 0, u64::MAX);
    let candidates = vec![
        probe,
        Engram::ZERO,
        e(0xFFFF, 0, 0, 0),
        e(0, 0xFEDC_BA98_7654_3210, 0x0F0F, 0xAAAA_AAAA_AAAA_AAAA),
        e(1, 2, 4, 8),
    ];
    let batch = EngramLib::jaccard_similarities(&probe, &candidates);
    assert_eq!(batch.len(), candidates.len());
    for (i, c) in candidates.iter().enumerate() {
        assert_eq!(batch[i], jaccard::similarity(&probe, c), "candidate {i}");
    }
}


// ── Chest placement key (ADR-026), vectors shared with the Swift port ──────

use engram_lib::chest_placement;

#[test]
fn morton_key_vectors() {
    let fp = e(0x0123456789ABCDEF, 0xFEDCBA9876543210, 0x0F0F0F0F0F0F0F0F, 0xAAAAAAAAAAAAAAAA);
    assert_eq!(chest_placement::key(&fp).words, [0x0153494B6173682F, 0xC097888FA0B6F9BE, 0xFBACB3B49B8D9791, 0x3F2937711F490711,
                                                 0x15BB05FB15FA01FE, 0x11FE01BE11BE10FE, 0x88DC989C889C99D8, 0x89D8D9D8C9D989C9]);
    assert_eq!(chest_placement::key(&e(0, 0, 0, 0)).words, [0u64; 8]);
    assert_eq!(chest_placement::key(&e(u64::MAX, u64::MAX, u64::MAX, u64::MAX)).words, [u64::MAX; 8]);
}

#[test]
fn morton_key_single_bit_and_permutation_bijection() {
    // Fingerprint bit 0 → key bit 0 (ordering A) and key bit 2j+1 with permutation(j) == 0: j = 55, word 1 bit 16.
    let one = e(1 << 63, 0, 0, 0);
    assert_eq!(chest_placement::key(&one).words, [0x8000000000000000, 0x0000000000010000, 0, 0, 0, 0, 0, 0]);
    assert_eq!(chest_placement::permutation(55), 0);
    let mut seen = [false; 256];
    for i in 0..256 { seen[chest_placement::permutation(i)] = true; }
    assert!(seen.iter().all(|s| *s), "the permutation is a bijection on 0..256");
}

#[test]
fn morton_key_hex_round_trips_and_orders_like_the_key() {
    use engram_lib::morton_key::MortonKey;
    let key = MortonKey { words: [0x0153494B6173682F, 0xC097888FA0B6F9BE, 0xFBACB3B49B8D9791, 0x3F2937711F490711,
                                  0x15BB05FB15FA01FE, 0x11FE01BE11BE10FE, 0x88DC989C889C99D8, 0x89D8D9D8C9D989C9] };
    let hex = key.hex();
    assert_eq!(hex.len(), 128);
    assert!(hex.starts_with("0153494b6173682fc097888fa0b6f9be"));
    assert_eq!(MortonKey::from_hex(&hex), Some(key));
    assert_eq!(MortonKey::from_hex(&hex.to_uppercase()), Some(key));
    assert_eq!(MortonKey::from_hex(&hex[..127]), None);
    assert_eq!(MortonKey::from_hex(&"g".repeat(128)), None);
    let zero = MortonKey { words: [0; 8] };
    assert_eq!(zero.hex(), "0".repeat(128));
    assert!(zero.hex() < hex && zero < key);
}

// `from_hex` must accept exactly 128 hex digits. `u64::from_str_radix` takes a
// leading '+' (so "+153…" parses), so the length check is not enough on its own;
// these cases pin the per-character rule. Each splice keeps the length at 128,
// so a `None` comes from the bad character and not from the length check.

use engram_lib::MortonKey;

/// The fixture key from `morton_key_hex_round_trips_and_orders_like_the_key`,
/// with its 128-character lowercase name.
fn sample_hex() -> (MortonKey, String) {
    let key = MortonKey { words: [0x0153494B6173682F, 0xC097888FA0B6F9BE, 0xFBACB3B49B8D9791, 0x3F2937711F490711,
                                  0x15BB05FB15FA01FE, 0x11FE01BE11BE10FE, 0x88DC989C889C99D8, 0x89D8D9D8C9D989C9] };
    let hex = key.hex();
    (key, hex)
}

/// `hex` with the bytes at `at..at + with.len()` replaced by `with`. The
/// replacement is always the same width as the bytes it replaces.
fn splice(hex: &str, at: usize, with: &str) -> String {
    let mut s = hex.to_string();
    s.replace_range(at..at + with.len(), with);
    assert_eq!(s.len(), 128, "splice must keep the name at 128 characters");
    s
}

#[test]
fn morton_key_hex_rejects_plus_at_start_of_chunk_0() {
    let (_, hex) = sample_hex();
    let bad = splice(&hex, 0, "+");
    assert_eq!(MortonKey::from_hex(&bad), None, "a leading '+' in chunk 0 must be rejected");
}

#[test]
fn morton_key_hex_rejects_plus_at_start_of_chunk_3() {
    let (_, hex) = sample_hex();
    let bad = splice(&hex, 48, "+");
    assert_eq!(MortonKey::from_hex(&bad), None, "a leading '+' in chunk 3 (byte 48) must be rejected");
}

#[test]
fn morton_key_hex_rejects_minus_and_zeros_in_chunk_5() {
    let (_, hex) = sample_hex();
    let bad = splice(&hex, 80, &format!("-{}", "0".repeat(15)));
    assert_eq!(MortonKey::from_hex(&bad), None, "a '-' in chunk 5 (bytes 80..96) must be rejected");
}

#[test]
fn morton_key_hex_rejects_space_at_start_of_chunk_2() {
    let (_, hex) = sample_hex();
    let bad = splice(&hex, 32, " ");
    assert_eq!(MortonKey::from_hex(&bad), None, "a space at the start of chunk 2 must be rejected");
}

#[test]
fn morton_key_hex_rejects_plus_in_middle_of_chunk_4() {
    let (_, hex) = sample_hex();
    let bad = splice(&hex, 70, "+");
    assert_eq!(MortonKey::from_hex(&bad), None, "a '+' inside chunk 4 (byte 70) must be rejected");
}

#[test]
fn morton_key_hex_rejects_non_ascii() {
    // Drop the last two ASCII digits and append "é" (two UTF-8 bytes): the name
    // is 128 bytes, so the length check passes and the per-byte check must reject
    // the non-ASCII character before any byte slicing.
    let (_, hex) = sample_hex();
    let bad = format!("{}é", &hex[..126]);
    assert_eq!(bad.len(), 128);
    assert_eq!(MortonKey::from_hex(&bad), None, "a non-ASCII character must be rejected");
}

#[test]
fn morton_key_hex_accepts_mixed_case() {
    let (key, hex) = sample_hex();
    let mixed: String = hex
        .char_indices()
        .map(|(i, c)| if i % 2 == 0 { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() })
        .collect();
    assert_eq!(mixed.len(), 128);
    assert_ne!(mixed, hex, "the fixture must actually contain both cases");
    assert_eq!(MortonKey::from_hex(&mixed), Some(key));
}

#[test]
fn deal_and_range_index() {
    let keys: Vec<u32> = (0..10).collect();
    let ranges = chest_placement::deal(&keys, 4);
    let shape: Vec<(u32, u32, usize)> = ranges.iter().map(|r| (r.low, r.high, r.count)).collect();
    assert_eq!(shape, vec![(0, 3, 4), (4, 7, 4), (8, 9, 2)]);
    assert_eq!(chest_placement::range_index(&5, &ranges), Some(1));
    assert_eq!(chest_placement::range_index(&9, &ranges), Some(2));
    assert_eq!(chest_placement::range_index(&11, &ranges), None);
    assert!(chest_placement::deal::<u32>(&[], 4).is_empty());
    assert_eq!((chest_placement::CAPACITY, chest_placement::FILL), (500, 250));
}

#[test]
fn range_index_below_and_in_gap_is_none() {
    let ranges = chest_placement::deal(&[10u32, 11, 20, 21], 2);
    let shape: Vec<(u32, u32)> = ranges.iter().map(|r| (r.low, r.high)).collect();
    assert_eq!(shape, vec![(10, 11), (20, 21)]);
    assert_eq!(chest_placement::range_index(&5, &ranges), None);
    assert_eq!(chest_placement::range_index(&15, &ranges), None);
    assert_eq!(chest_placement::range_index(&10, &ranges), Some(0));
    assert_eq!(chest_placement::range_index(&21, &ranges), Some(1));
}

#[test]
fn session_distance_inverse_matches_static() {
    let a = Engram::ZERO;
    let b = e(u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    let session = EngramLib::session();
    assert_eq!(session.distance(&a, &b), 256);
    assert_eq!(session.distance(&a, &b), EngramLib::distance(&a, &b));
}
