// codechi:test zit
use super::super::*;
use super::support::*;

// -----------------------------------------------------------------
// Container pruning
// -----------------------------------------------------------------

#[test]
fn chain_has_prunable_filter_recognises_has_feature_flag() {
    assert!(BitmapEvaluator::chain_has_prunable_filter(&[
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
    ]));
    // Threshold filters are NOT prunable.
    assert!(!BitmapEvaluator::chain_has_prunable_filter(&[
        Filter::Trustworthy
    ]));
}

#[test]
fn container_survives_drops_only_provably_excluded() {
    let chain = vec![Filter::HasFeatureFlag(DrawerFeatureFlags::IS_PINNED)];
    let empty_fp = ContainerFingerprint::new(0, 0, 0);
    // Empty OR cannot satisfy a set-bit filter — drop.
    assert!(!BitmapEvaluator::container_survives(&chain, empty_fp));
    // Non-empty OR with the bit set — keep.
    let fp = ContainerFingerprint::new(0, DrawerFeatureFlags::IS_PINNED, 0);
    assert!(BitmapEvaluator::container_survives(&chain, fp));
}

#[test]
fn container_survives_passes_threshold_filters_through() {
    // Threshold filters cannot be decided from an OR — they must
    // never exclude a container.
    let chain = vec![Filter::Trustworthy];
    let empty_fp = ContainerFingerprint::new(0, 0, 0);
    assert!(BitmapEvaluator::container_survives(&chain, empty_fp));
}
