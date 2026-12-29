// codechi:test zit
//! § 2: `BitmapEvaluator::container_survives`.

use locus_kit::bitmap_evaluator::BitmapEvaluator;
use locus_kit::container_fingerprint_store::ContainerFingerprint;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::filter::Filter;

// ---------------------------------------------------------------------------
// § 2 — container_survives
// ---------------------------------------------------------------------------

#[test]
fn container_survives_set_bit_present_passes() {
    // Fingerprint holds the required bit → container survives.
    let with_voice =
        ContainerFingerprint::new(0, DrawerFeatureFlags::HAS_VOICE, 0);
    assert!(BitmapEvaluator::container_survives(
        &[Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE)],
        with_voice
    ));
}

#[test]
fn container_survives_set_bit_absent_prunes() {
    // Fingerprint does not hold the required bit → container pruned.
    let with_image =
        ContainerFingerprint::new(0, DrawerFeatureFlags::HAS_IMAGE, 0);
    assert!(!BitmapEvaluator::container_survives(
        &[Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE)],
        with_image
    ));
}

#[test]
fn container_survives_threshold_filter_never_prunes() {
    // Threshold filters (CurrentlyBelieve) yield no sound OR-based exclusion.
    let with_image = ContainerFingerprint::new(0, DrawerFeatureFlags::HAS_IMAGE, 0);
    assert!(BitmapEvaluator::container_survives(
        &[Filter::CurrentlyBelieve],
        with_image
    ));
}

#[test]
fn container_survives_conjunction_missing_conjunct_prunes() {
    // All([hasVoice, hasImage]) against a fingerprint with only hasVoice:
    // the hasImage conjunct fails → container pruned.
    let with_voice = ContainerFingerprint::new(0, DrawerFeatureFlags::HAS_VOICE, 0);
    assert!(!BitmapEvaluator::container_survives(
        &[Filter::All(vec![
            Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
            Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_IMAGE),
        ])],
        with_voice
    ));
}

#[test]
fn container_survives_disjunction_one_satisfiable_disjunct_passes() {
    // Any([hasVoice, hasImage]) against a fingerprint with hasVoice:
    // the hasVoice disjunct is satisfiable → container survives.
    let with_voice = ContainerFingerprint::new(0, DrawerFeatureFlags::HAS_VOICE, 0);
    assert!(BitmapEvaluator::container_survives(
        &[Filter::Any(vec![
            Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
            Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_IMAGE),
        ])],
        with_voice
    ));
}

#[test]
fn container_survives_negation_gives_no_exclusion() {
    // Not gives no sound OR-based exclusion → container always survives.
    let with_image = ContainerFingerprint::new(0, DrawerFeatureFlags::HAS_IMAGE, 0);
    assert!(BitmapEvaluator::container_survives(
        &[Filter::Not(Box::new(Filter::HasFeatureFlag(
            DrawerFeatureFlags::HAS_VOICE
        )))],
        with_image
    ));
}
