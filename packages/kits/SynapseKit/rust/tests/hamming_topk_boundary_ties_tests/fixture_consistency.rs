// codechi:test rit
//! The fixture's hashes and distances are this port's values.

use super::*;

/// FNV-1a 64 as SPEC B-6 defines the vec_hash tie key: offset basis
/// 0xcbf29ce484222325, prime 0x100000001b3, over the 32 little-endian wire
/// bytes. Written out here (not imported) so the test pins the definition,
/// not the crate's private helper.
fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

// ── Tests ────────────────────────────────────────────────────────────────────

/// The fixture's own consistency: every expected entry's vec_hash equals this
/// port's FNV-1a 64 over the candidate's 32 wire bytes, every expected
/// distance equals the kernel-gated Hamming distance to the probe, and each
/// case's tie group is at least 40 wide at the boundary. A drift here means
/// the wire-byte hash does not match the fixture.
#[test]
fn fixture_hashes_and_distances_are_this_ports_values() {
    let f = load_fixture();
    assert_eq!(f.candidates.len(), 300);
    let by_id: std::collections::HashMap<&str, &Engram> =
        f.candidates.iter().map(|c| (c.item_id.as_str(), &c.engram)).collect();
    for c in &f.cases {
        assert!(c.tie_group_size >= 40, "k={}: tie group at the boundary must be ≥40 wide", c.k);
        assert_eq!(c.expected.len(), c.k);
        assert_eq!(c.expected.last().map(|e| e.distance), Some(c.boundary_distance));
        for e in &c.expected {
            let engram = by_id[e.item_id.as_str()];
            assert_eq!(fnv1a64(&engram.wire_bytes()), e.vec_hash, "k={}: vec_hash drift for {}", c.k, e.item_id);
            assert_eq!(EngramLib::distance(&f.probe, engram) as i32, e.distance,
                       "k={}: distance drift for {}", c.k, e.item_id);
        }
    }
}
