// codechi:test rit
use std::collections::BTreeMap;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::filter::Filter;
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};

use super::support::{
    connected, full_frame, open_estate, substrate_error, walk_only_fixture, CORRUPT_LINEAGE, RECALL_NOW,
};

/// Walk hydration refusal: the walk target's stored lineage is not UUID text,
/// so hydrating it raises `CorruptStoredValue`. The recipe must surface that
/// as `SubstrateError { operation: "get_drawers_matching_frame", .. }`, not
/// emit the walk row with empty content.
#[test]
fn connected_recall_surfaces_walk_hydration_refusal() {
    let estate = open_estate();
    let (anchor, target) = walk_only_fixture(&estate, AdjectiveSensitivity::Normal);
    estate
        .storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([(
                "lineageID".to_string(),
                TypedValue::Text(CORRUPT_LINEAGE.to_string()),
            )]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(target.id.clone())),
        )
        .expect("overwrite the walk target's lineage");

    // Precondition: the corruption makes the walk target unreadable through
    // the hydration verb the recipe uses.
    let hydrate = estate.coord.get_drawers_matching_frame(
        &estate.handle,
        std::slice::from_ref(&target.id),
        &full_frame(Filter::Unconfirmed, 1),
    );
    assert!(
        hydrate.is_err(),
        "precondition: the corrupt walk target must be unreadable; got {hydrate:?}"
    );
    // Precondition: the anchor lane still reads, so the recipe's error can only
    // come from walk hydration.
    let anchors = estate
        .coord
        .recall(&estate.handle, full_frame(Filter::Unconfirmed, 20), RECALL_NOW)
        .expect("precondition: the anchor window still recalls past the corrupt row");
    assert!(
        anchors.iter().any(|d| d.id == anchor.id),
        "precondition: the anchor must be recalled"
    );

    let err = substrate_error(connected(&estate, Filter::Unconfirmed));
    assert_eq!(
        err.operation, "get_drawers_matching_frame",
        "a walk hydration error must propagate under the hydration verb's label; got {err:?}"
    );
}

/// Filter-excluded walk row: the caller filter `Sensitivity(Normal)` admits the
/// anchor but not the `Elevated` walk target. Hydration returns no body for
/// the target, so the recipe must drop it (SPEC § 4.13 step 5) rather than
/// emit it with empty content.
#[test]
fn connected_recall_drops_filter_excluded_walk_row() {
    let estate = open_estate();
    let (anchor, target) = walk_only_fixture(&estate, AdjectiveSensitivity::Elevated);

    // Precondition: unfiltered, the walk reaches the target, so its absence
    // below is the filter's doing.
    let open = connected(&estate, Filter::Unconfirmed).expect("unfiltered connected recall");
    assert!(
        open.iter().any(|m| m.id == target.id && m.source == "walk"),
        "precondition: the walk must reach the target; got {open:?}"
    );

    let matches = connected(&estate, Filter::Sensitivity(AdjectiveSensitivity::Normal))
        .expect("filtered connected recall");
    assert!(
        matches.iter().any(|m| m.id == anchor.id),
        "the filter admits the anchor; got {matches:?}"
    );
    assert!(
        matches.iter().all(|m| m.id != target.id),
        "a walk-only id the caller filter excludes must be dropped; got {matches:?}"
    );
    assert!(
        matches.iter().all(|m| !m.content.is_empty()),
        "every emitted row must carry its body; got {matches:?}"
    );
}
