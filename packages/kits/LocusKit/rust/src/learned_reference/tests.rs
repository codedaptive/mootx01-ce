// codechi:test zit
use super::*;
use crate::estate_types::LatticeAnchor;

fn sample() -> LearnedReference {
    LearnedReference::new(
        "lr-1".to_string(),
        "catalog:docs".to_string(),
        "https://example.com/spec".to_string(),
        LatticeAnchor::udc("004"),
        "learner".to_string(),
        1_700_000_000,
    )
}

#[test]
fn defaults_match_swift_initializer() {
    let r = sample();
    assert_eq!(r.adjective_bitmap, 0);
    assert_eq!(r.operational_bitmap, 0);
    assert_eq!(r.provenance_bitmap, 0);
    assert_eq!(r.tombstoned_at, None);
    assert_eq!(r.removed_by_batch, None);
}

#[test]
fn lattice_anchor_round_trips() {
    let r = sample();
    assert_eq!(r.lattice_anchor.udc_code, "004");
}

#[test]
fn equality_includes_every_field() {
    let a = sample();
    let mut b = sample();
    assert_eq!(a, b);
    b.handle = "https://example.com/other".to_string();
    assert_ne!(a, b);
}

// Operational bitmap conformance (cookbook §2.4).

fn with_op(op: i64) -> LearnedReference {
    let mut r = sample();
    r.operational_bitmap = op;
    r
}

#[test]
fn refresh_policy_decodes_scale_gapped() {
    assert_eq!(with_op(0).refresh_policy(), RefreshPolicy::None);
    assert_eq!(with_op(16).refresh_policy(), RefreshPolicy::Monthly);
    assert_eq!(with_op(24).refresh_policy(), RefreshPolicy::Weekly);
    assert_eq!(with_op(32).refresh_policy(), RefreshPolicy::Daily);
    assert_eq!(with_op(48).refresh_policy(), RefreshPolicy::OnDemand);
    assert_eq!(with_op(56).refresh_policy(), RefreshPolicy::Realtime);
    // scale-gap sentinel falls back to None
    assert_eq!(with_op(8).refresh_policy(), RefreshPolicy::None);
}

#[test]
fn drift_severity_decodes_scale_gapped() {
    assert_eq!(with_op(0 << 6).drift_severity(), DriftSeverity::None);
    assert_eq!(with_op(16 << 6).drift_severity(), DriftSeverity::Minor);
    assert_eq!(with_op(32 << 6).drift_severity(), DriftSeverity::Major);
    assert_eq!(with_op(48 << 6).drift_severity(), DriftSeverity::Critical);
    assert_eq!(with_op(8 << 6).drift_severity(), DriftSeverity::None);
}

#[test]
fn mode_decodes_bit_twelve() {
    assert_eq!(with_op(0).mode(), LearnMode::ByReference);
    assert_eq!(with_op(1 << 12).mode(), LearnMode::ByIngestion);
}

#[test]
fn source_decodes_contiguous() {
    assert_eq!(
        with_op(0 << 13).acquisition_source(),
        LearnedReferenceSource::User
    );
    assert_eq!(
        with_op(1 << 13).acquisition_source(),
        LearnedReferenceSource::Federation
    );
    assert_eq!(
        with_op(2 << 13).acquisition_source(),
        LearnedReferenceSource::HouseholdPairing
    );
    assert_eq!(
        with_op(3 << 13).acquisition_source(),
        LearnedReferenceSource::FleetPairing
    );
    assert_eq!(
        with_op(4 << 13).acquisition_source(),
        LearnedReferenceSource::TierInheritance
    );
    assert_eq!(
        with_op(5 << 13).acquisition_source(),
        LearnedReferenceSource::PairedEstate
    );
    // reserved raw falls back to User
    assert_eq!(
        with_op(6 << 13).acquisition_source(),
        LearnedReferenceSource::User
    );
}

#[test]
fn composite_operational_decodes_all_axes_independently() {
    // refresh=weekly(24) | drift=major(32<<6) | mode=byIngestion(1<<12)
    // | source=federation(1<<13)
    let op = 24_i64 | (32_i64 << 6) | (1_i64 << 12) | (1_i64 << 13);
    let r = with_op(op);
    assert_eq!(r.refresh_policy(), RefreshPolicy::Weekly);
    assert_eq!(r.drift_severity(), DriftSeverity::Major);
    assert_eq!(r.mode(), LearnMode::ByIngestion);
    assert_eq!(r.acquisition_source(), LearnedReferenceSource::Federation);
}
