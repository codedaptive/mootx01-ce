// codechi:test zit
// EstateFingerprintFamilies::fingerprint: which drawer fields move it.

use super::{sample, UUID_A, UUID_B};
use crate::drawer_fingerprint::EstateFingerprintFamilies;

/// Field sensitivity, bitmap field: flipping bits in the bitmap
/// triple shifts the fingerprint. Without this the bitmap facet is
/// not actually routed through block 0.
#[test]
fn fingerprint_sensitive_to_bitmap_field() {
    let fam = EstateFingerprintFamilies::new(UUID_A);
    let mut a = sample("547");
    a.adjective_bitmap = 0;
    let mut b = sample("547");
    b.adjective_bitmap = 0xFFFF_FFFF_FFFF_FFFFu64 as i64;
    assert_ne!(fam.fingerprint(&a), fam.fingerprint(&b));
}

/// Field sensitivity, provenance field.
#[test]
fn fingerprint_sensitive_to_provenance_field() {
    let fam = EstateFingerprintFamilies::new(UUID_A);
    let mut a = sample("547");
    a.provenance = 0;
    let mut b = sample("547");
    b.provenance = 0xFFFF_FFFFu64 as i64;
    assert_ne!(fam.fingerprint(&a), fam.fingerprint(&b));
}

/// Field sensitivity, lineage field: a new lineage_id changes the
/// fingerprint via block 2's lineage hash.
#[test]
fn fingerprint_sensitive_to_lineage_field() {
    let fam = EstateFingerprintFamilies::new(UUID_A);
    let mut a = sample("547");
    a.lineage_id = uuid::Uuid::parse_str(UUID_A).unwrap();
    let mut b = sample("547");
    b.lineage_id = uuid::Uuid::parse_str(UUID_B).unwrap();
    assert_ne!(fam.fingerprint(&a), fam.fingerprint(&b));
}

/// I-17 deterministic null: cross-noun-deferred sub-fields take
/// zero, so two drawers identical in their populated fields produce
/// bit-identical fingerprints. Establishes that the AmbientSample-only
/// deferred slots (defer pattern, completion bucket, behavioral recency,
/// stream-source bitset) are not accidentally being seeded from elsewhere.
#[test]
fn i17_null_holds_for_identical_drawers() {
    let fam = EstateFingerprintFamilies::new(UUID_A);
    let a = sample("547");
    let b = sample("547");
    // Same lineage too, so block 2 hashes match.
    let mut a2 = a;
    let mut b2 = b;
    a2.lineage_id = uuid::Uuid::parse_str(UUID_A).unwrap();
    b2.lineage_id = uuid::Uuid::parse_str(UUID_A).unwrap();
    assert_eq!(fam.fingerprint(&a2), fam.fingerprint(&b2));
}
