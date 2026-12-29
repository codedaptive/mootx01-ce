// codechi:test zit
// One behaviour's tests (bitmap-tier filtering); 193 lines, stays whole under the small-files 300-line test rule.
use super::super::*;
use super::support::*;
use crate::bitmap_evaluator::bit_layout::{PROV_CHANNEL_MASK, PROV_CHANNEL_SHIFT};

// -----------------------------------------------------------------
// Tombstone exclusion
// -----------------------------------------------------------------

#[test]
fn tombstoned_state_is_excluded_independent_of_chain() {
    let store = make_store();
    let mut d = base_drawer("d1");
    d.adjective_bitmap = State::Tombstoned.raw_value();
    // Even if the caller asks for the terminal cluster, the
    // tombstone is dropped at the bitmap tier per § 7.9.4.
    let frame = make_frame(vec![Filter::StateInCluster(StateCluster::Terminal)]);
    let result = BitmapEvaluator::evaluate(&frame, &[d], store.as_ref(), &BTreeMap::new()).unwrap();
    assert!(result.is_empty());
}

// -----------------------------------------------------------------
// State clusters
// -----------------------------------------------------------------

#[test]
fn state_in_cluster_know_now() {
    let store = make_store();
    let mut active = base_drawer("a");
    active.adjective_bitmap = State::Active.raw_value();
    let mut past = base_drawer("p");
    past.adjective_bitmap = State::Withdrawn.raw_value();
    let frame = make_frame(vec![Filter::StateInCluster(StateCluster::KnowNow)]);
    let result = BitmapEvaluator::evaluate(&frame, &[active, past], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "a");
}

#[test]
fn state_in_cluster_knew_past() {
    let store = make_store();
    let mut active = base_drawer("a");
    active.adjective_bitmap = State::Active.raw_value();
    let mut withdrawn = base_drawer("w");
    withdrawn.adjective_bitmap = State::Withdrawn.raw_value();
    let frame = make_frame(vec![Filter::StateInCluster(StateCluster::KnewPast)]);
    let result =
        BitmapEvaluator::evaluate(&frame, &[active, withdrawn], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "w");
}

// -----------------------------------------------------------------
// Trust axis
// -----------------------------------------------------------------

#[test]
fn trustworthy_default_excludes_high_trust_rows() {
    let store = make_store();
    let mut low = base_drawer("low");
    // Trust::Observed = 1 (< 4) → trustworthy.
    low.adjective_bitmap = Trust::Observed.raw_value() << 18;
    let mut hi = base_drawer("hi");
    // Trust::Derived = 4 → not trustworthy, default excludes.
    hi.adjective_bitmap = Trust::Derived.raw_value() << 18;
    let frame = make_frame(vec![]);
    let result = BitmapEvaluator::evaluate(&frame, &[low, hi], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "low");
}

#[test]
fn requires_confirmation_filter() {
    let store = make_store();
    let mut hi = base_drawer("hi");
    hi.adjective_bitmap = Trust::Derived.raw_value() << 18;
    // Caller widens — Derived is now allowed.
    let frame = make_frame(vec![Filter::RequiresConfirmation]);
    let result = BitmapEvaluator::evaluate(&frame, &[hi], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
}

// -----------------------------------------------------------------
// Provenance axes
// -----------------------------------------------------------------

#[test]
fn ordinary_default_recall_includes_unconfirmed() {
    let store = make_store();
    let mut unconfirmed = base_drawer("u");
    // Override the helper's default — leave confirmation at 0.
    unconfirmed.provenance = 0;
    let frame = make_frame(vec![]);
    let result = BitmapEvaluator::evaluate(&frame, &[unconfirmed], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
}

#[test]
fn explicit_user_confirmed_filter_excludes_unconfirmed() {
    let store = make_store();
    let mut unconfirmed = base_drawer("u");
    unconfirmed.provenance = 0;
    let frame = make_frame(vec![Filter::UserConfirmed]);
    let result = BitmapEvaluator::evaluate(&frame, &[unconfirmed], store.as_ref(), &BTreeMap::new()).unwrap();
    assert!(result.is_empty());
}

#[test]
fn automated_confirmed_only_admits_automated_excludes_user() {
    let store = make_store();
    let mut model = base_drawer("m");
    model.provenance = Confirmation::AutomatedConfirmed.raw_value() << 18;
    let user = base_drawer("u"); // base_drawer already sets UserConfirmed
    let frame = make_frame(vec![Filter::AutomatedConfirmedOnly]);
    let result = BitmapEvaluator::evaluate(&frame, &[model, user], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "m");
}

#[test]
fn source_type_filter() {
    let store = make_store();
    let mut d = base_drawer("d");
    d.provenance |= SourceType::Canonical.raw_value();
    let frame = make_frame(vec![Filter::SourceType(SourceType::Canonical)]);
    let result = BitmapEvaluator::evaluate(&frame, &[d], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
}

#[test]
fn channel_filter_uses_canonical_six_bit_field() {
    let store = make_store();
    let mut d = base_drawer("d");
    d.provenance |= Channel::McpAgent.raw_value() << 6; // Channel field at bits 6–11, per cookbook §2.5.
    let frame = make_frame(vec![Filter::Channel(Channel::McpAgent)]);
    let result = BitmapEvaluator::evaluate(&frame, &[d], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
}

#[test]
fn confidence_at_least_filter() {
    let store = make_store();
    let mut hi = base_drawer("hi");
    hi.provenance |= Confidence::High.raw_value() << 24; // cookbook §2.5 bits 24-29
    let mut low = base_drawer("low");
    low.provenance |= Confidence::Low.raw_value() << 24;
    let frame = make_frame(vec![Filter::ConfidenceAtLeast(Confidence::Medium)]);
    let result = BitmapEvaluator::evaluate(&frame, &[hi, low], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "hi");
}

// -----------------------------------------------------------------
// Operational axes
// -----------------------------------------------------------------

#[test]
fn has_feature_flag_uses_or_semantics() {
    let store = make_store();
    let mut d = base_drawer("d");
    d.operational_bitmap = DrawerFeatureFlags::IS_PINNED;
    let frame = make_frame(vec![Filter::HasFeatureFlag(
        DrawerFeatureFlags::IS_PINNED | DrawerFeatureFlags::HAS_VOICE,
    )]);
    let result = BitmapEvaluator::evaluate(&frame, &[d], store.as_ref(), &BTreeMap::new()).unwrap();
    // At least one bit set → matches.
    assert_eq!(result.len(), 1);
}

#[test]
fn exportable_and_contained_axes() {
    let store = make_store();
    let mut pub_ = base_drawer("pub");
    pub_.adjective_bitmap = AdjectiveExportability::Public.raw_value() << 12;
    let frame = make_frame(vec![Filter::Exportable]);
    let result = BitmapEvaluator::evaluate(&frame, &[pub_.clone()], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    let frame = make_frame(vec![Filter::Contained]);
    let result = BitmapEvaluator::evaluate(&frame, &[pub_], store.as_ref(), &BTreeMap::new()).unwrap();
    assert!(result.is_empty());
}

// -----------------------------------------------------------------
// Provenance channel mask: explicit guard
// -----------------------------------------------------------------

#[test]
fn provenance_channel_constants_match_canonical_six_bit_field() {
    // Direct assertion: the constants used by `Filter::Channel` are the canonical
    // six-bit field. Cookbook §2.5 v0.6: channel at bits 6-11.
    assert_eq!(PROV_CHANNEL_MASK, 0xFC0);
    assert_eq!(PROV_CHANNEL_SHIFT, 6);
}
