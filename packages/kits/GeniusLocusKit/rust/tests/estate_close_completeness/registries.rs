// codechi:test zit
//! Twin of Swift `EstateCloseCompletenessTests.closeClearsEveryPerEstateRegistry`.

use std::collections::BTreeSet;

use super::populate::populate;
use super::support::{open_frozen_unprovisioned, provision};

/// The per-estate registries this test's build does not fill, each with why.
/// Every other declared registry is filled by `populate` on the provisioned
/// estate or by the frozen estate.
fn not_populated() -> Vec<&'static str> {
    // `bulk_pair_scorers` is filled by the bulk lane of `pair_scorer_for` only
    // in a build with the `cross-encoder` feature; with it, `populate` fills it.
    // A failed queued trace insert is needed to enter the writer's back-off state.
    if cfg!(feature = "cross-encoder") { vec!["recall_trace_write_calm"] }
    else { vec!["bulk_pair_scorers", "recall_trace_write_calm"] }
}

#[test]
fn close_clears_every_per_estate_registry() {
    let (mut coord, handle) = provision();
    populate(&mut coord, &handle);
    let frozen = open_frozen_unprovisioned(&mut coord);

    let declared: BTreeSet<&str> = coord.declared_registry_names().into_iter().collect();
    let resident: BTreeSet<&str> = coord
        .resident_registries(&handle)
        .into_iter()
        .chain(coord.resident_registries(&frozen))
        .collect();
    let not_populated: BTreeSet<&str> = not_populated().into_iter().collect();
    let overlap: Vec<&&str> = resident.intersection(&not_populated).collect();
    assert!(
        overlap.is_empty(),
        "listed in NOT_POPULATED yet holding a handle before close: {overlap:?}; take them off the list"
    );
    // The resident registries and NOT_POPULATED together are exactly the
    // declared ones (resident ones are declared by construction).
    let accounted: BTreeSet<&str> = resident.union(&not_populated).copied().collect();
    let missing: Vec<&&str> = declared.difference(&accounted).collect();
    let unknown: Vec<&&str> = accounted.difference(&declared).collect();
    assert!(
        missing.is_empty() && unknown.is_empty(),
        "declared per-estate registries neither holding a handle before close nor in NOT_POPULATED: \
         {missing:?}; NOT_POPULATED names that are no declared registry: {unknown:?}. A new registry is \
         populated in populate.rs or listed in NOT_POPULATED with what it would need."
    );

    for h in [handle, frozen] {
        coord.close(&h).expect("close must succeed");
        let resident_after = coord.resident_registries(&h);
        assert!(
            resident_after.is_empty(),
            "close left these per-estate registries holding the handle: {resident_after:?}. \
             Handles are equal across reopens, so each would resolve on the next open of this \
             estate. Remove the handle from each in EstateCoordinator::close."
        );
    }
}
