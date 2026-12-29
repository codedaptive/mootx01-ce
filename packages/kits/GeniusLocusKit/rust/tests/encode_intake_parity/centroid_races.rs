// codechi:test zit
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::RecallEvidencePath;
use genius_locus_kit::WriteMode;

use crate::encode_intake_support::{capture_frame, hybrid_request, provision_glk_estate, NOW};

/// A lost centroid race cannot turn an already committed impatient capture into a failure.
/// Phase one forces `DERIVED_CENTROID_FOLD_ATTEMPTS - 1` losses: the capture commits its fold
/// only by retrying through every one, so a following fold finds no forced loss left over.
/// Phase two forces `DERIVED_CENTROID_FOLD_ATTEMPTS` losses: the capture still returns Ok and
/// leaves the estate owed a centroid rebuild through the dirty marker.
/// Swift twin: `impatientCaptureSurvivesLostCentroidRaces`.
#[test]
fn impatient_capture_survives_lost_centroid_races() {
    let (mut coord, handle) = provision_glk_estate();

    coord.force_centroid_commit_losses_for_tests(EstateCoordinator::DERIVED_CENTROID_FOLD_ATTEMPTS - 1);
    let result = coord.capture_with_mode(
        &handle,
        capture_frame("kingfisher heron osprey wading bird estuary content"),
        NOW,
        WriteMode::Impatient,
    );
    assert!(result.is_ok(), "lost centroid races short of the limit must not fail capture: {result:?}");
    let drawer = result.unwrap();
    coord.fold_container_centroid_sources(&handle, std::slice::from_ref(&drawer.id), NOW + 1)
        .expect("no forced loss left over: the capture's retries consumed all of them");
    let recalled = coord
        .recall_scored(&handle, hybrid_request("heron wading bird"), NOW + 1)
        .expect("recall after impatient capture");
    assert!(
        recalled.hits.iter().any(|hit| {
            hit.drawer.as_ref().map(|d| d.id.as_str()) == Some(drawer.id.as_str())
                && hit.sources.contains(&RecallEvidencePath::CorpusBm25)
        }),
        "the captured drawer must recall through the corpus lane"
    );
    coord.settle_container_centroids(&handle, NOW + 1).expect("settle centroids");
    assert!(!coord.container_centroids_owed(&handle).unwrap(), "centroid debt is clear");

    coord.force_centroid_commit_losses_for_tests(EstateCoordinator::DERIVED_CENTROID_FOLD_ATTEMPTS);
    let result = coord.capture_with_mode(
        &handle,
        capture_frame("quartz feldspar mica granite mountain content"),
        NOW + 2,
        WriteMode::Impatient,
    );
    assert!(result.is_ok(), "exhausted centroid races must not fail capture: {result:?}");
    let drawer = result.unwrap();
    assert!(coord.container_centroids_owed(&handle).unwrap(), "the estate owes a centroid rebuild");
    coord.fold_container_centroid_sources(&handle, &[drawer.id], NOW + 3)
        .expect("all forced losses were consumed by the capture");
    coord.settle_container_centroids(&handle, NOW + 3).expect("settle centroids");
    assert!(!coord.container_centroids_owed(&handle).unwrap(), "the rebuild clears the debt");
}
