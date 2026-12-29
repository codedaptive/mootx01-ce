// codechi:test rit
// EstateFingerprintFamilies: seed derivation and replica determinism.

use super::{sample, UUID_A, UUID_B};
use crate::drawer_fingerprint::EstateFingerprintFamilies;

/// Determinism: same UUID always produces the same base seed.
#[test]
fn base_seed_deterministic() {
    let s1 = EstateFingerprintFamilies::base_seed(UUID_A);
    let s2 = EstateFingerprintFamilies::base_seed(UUID_A);
    assert_eq!(s1, s2);
}

/// Different UUIDs produce different base seeds.
#[test]
fn base_seed_diverges_on_uuid() {
    let s1 = EstateFingerprintFamilies::base_seed(UUID_A);
    let s2 = EstateFingerprintFamilies::base_seed(UUID_B);
    assert_ne!(s1, s2);
}

/// Replica agreement (the central determinism contract): two
/// EstateFingerprintFamilies built from the same UUID produce
/// bit-identical fingerprints for the same drawer.
#[test]
fn replica_agreement_for_same_uuid_and_drawer() {
    let fam_a = EstateFingerprintFamilies::new(UUID_A);
    let fam_b = EstateFingerprintFamilies::new(UUID_A);
    let d = sample("547");
    assert_eq!(fam_a.fingerprint(&d), fam_b.fingerprint(&d));
}

/// Different estates produce different fingerprints for the same
/// drawer (the per-estate hyperplane families really do diversify).
#[test]
fn different_estates_differ_for_same_drawer() {
    let fam_a = EstateFingerprintFamilies::new(UUID_A);
    let fam_b = EstateFingerprintFamilies::new(UUID_B);
    let d = sample("547");
    assert_ne!(fam_a.fingerprint(&d), fam_b.fingerprint(&d));
}

/// Per-block family independence — the landmine guard
/// (`deterministic fingerprint seed derivation`): the four
/// families must not collapse to a single family or to the same
/// canonical hash. If `diversified_seed` ever stops mixing, this
/// test catches the regression.
#[test]
fn four_families_distinct() {
    let fam = EstateFingerprintFamilies::new(UUID_A);
    let h0 = fam.families[0].canonical_hash();
    let h1 = fam.families[1].canonical_hash();
    let h2 = fam.families[2].canonical_hash();
    let h3 = fam.families[3].canonical_hash();
    assert_ne!(h0, h1);
    assert_ne!(h0, h2);
    assert_ne!(h0, h3);
    assert_ne!(h1, h2);
    assert_ne!(h1, h3);
    assert_ne!(h2, h3);
}

/// Estate-UUID byte is the low byte of `substrate_types::fnv::hash64(estate_uuid)`.
#[test]
fn estate_uuid_byte_is_low_byte_of_fnv() {
    let fam = EstateFingerprintFamilies::new(UUID_A);
    assert_eq!(
        fam.estate_uuid_byte(),
        substrate_types::fnv::hash64(UUID_A) as u8
    );
}
