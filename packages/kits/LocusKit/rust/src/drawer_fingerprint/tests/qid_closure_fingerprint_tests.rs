// codechi:test rit
// EstateFingerprintFamilies::fingerprint: the Q-ID closure facet.

use super::{sample, UUID_A};
use crate::drawer_fingerprint::EstateFingerprintFamilies;

/// A QID with taxonomic ancestors moves the fingerprint vs a no-ancestor
/// QID. Q146 has P31/P279 ancestors in the pinned snapshot → nonzero
/// qid_closure_hash; Q42 is absent → empty closure → 0. With lineage and
/// every other facet pinned identical, the fingerprints must differ. This
/// is an end-to-end proof that the QID facet (direct + closure) is routed
/// into block 1; the closure-only isolation (that the sorted "|"-joined
/// closure hashes to a stable nonzero value) is pinned by the QIDClosure
/// golden tests in LatticeLib.
#[test]
fn qid_closure_moves_fingerprint() {
    if !lattice_lib::qid_closure::is_available() {
        return; // pinned artifact unavailable
    }
    let fam = EstateFingerprintFamilies::new(UUID_A);
    // Pin lineage_id on both so the ONLY moving facet is the QID (direct +
    // closure). Without this, the random per-`new` lineage_id would differ
    // and the test would pass for the wrong reason.
    let lineage = uuid::Uuid::parse_str(UUID_A).unwrap();
    let mut with_ancestors = sample("547");
    with_ancestors.lineage_id = lineage;
    with_ancestors.wikidata_qid = Some("Q146".to_string());
    let mut without_ancestors = sample("547");
    without_ancestors.lineage_id = lineage;
    without_ancestors.wikidata_qid = Some("Q42".to_string());
    assert_ne!(
        fam.fingerprint(&with_ancestors),
        fam.fingerprint(&without_ancestors)
    );
}

/// Two drawers with the same QID produce the same fingerprint (the closure
/// lookup is deterministic).
#[test]
fn same_qid_same_fingerprint() {
    let fam = EstateFingerprintFamilies::new(UUID_A);
    // `Drawer::new` assigns a random `lineage_id`; pin both to the same
    // value so the lineage facet (block 2) is identical and the only thing
    // under test is that the Q146 closure resolves identically.
    let lineage = uuid::Uuid::parse_str(UUID_A).unwrap();
    let mut a = sample("547");
    a.lineage_id = lineage;
    a.wikidata_qid = Some("Q146".to_string());
    let mut b = sample("547");
    b.lineage_id = lineage;
    b.wikidata_qid = Some("Q146".to_string());
    assert_eq!(fam.fingerprint(&a), fam.fingerprint(&b));
}
