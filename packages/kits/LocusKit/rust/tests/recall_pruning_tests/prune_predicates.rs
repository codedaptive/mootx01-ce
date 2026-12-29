// codechi:test zit
//! § 1: `BitmapEvaluator::chain_has_prunable_filter`.

use locus_kit::bitmap_evaluator::BitmapEvaluator;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::filter::Filter;

// ---------------------------------------------------------------------------
// § 1 — Prune predicates
// ---------------------------------------------------------------------------

#[test]
fn chain_has_prunable_filter_true_for_has_feature_flag() {
    // HasFeatureFlag is the canonical set-bit filter; the chain is prunable.
    assert!(BitmapEvaluator::chain_has_prunable_filter(&[
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE)
    ]));
}

#[test]
fn chain_has_prunable_filter_true_for_nested_all() {
    // A HasFeatureFlag nested inside All makes the chain prunable.
    assert!(BitmapEvaluator::chain_has_prunable_filter(&[Filter::All(
        vec![Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_IMAGE)]
    )]));
}

#[test]
fn chain_has_prunable_filter_false_for_threshold_only_chain() {
    // Threshold/state filters cannot prune via an OR; the chain is not prunable.
    assert!(!BitmapEvaluator::chain_has_prunable_filter(&[
        Filter::CurrentlyBelieve,
        Filter::Trustworthy,
    ]));
}
