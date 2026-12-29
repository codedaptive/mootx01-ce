// codechi:test zit
//! `Estate::propose` stamps the proposal with the target drawer's sensitivity.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::frames::CaptureFrame;
use locus_kit::frames::ProposeFrame;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::proposal_operational::ProposalKind;
use std::sync::Arc;

use super::support::*;

// ─── Test 3: Estate::propose stamps proposal adjective sensitivity ────────────

/// A proposal inherits its target drawer's sensitivity tier in bits 6–11 of
/// `adjective_bitmap` (§D.2). Three tiers verified: Normal, Elevated, Secret.
#[test]
fn propose_inherits_target_drawer_sensitivity() {
    // Use all three distinct tiers to verify the proposal stamps each one.
    for sensitivity in [
        AdjectiveSensitivity::Normal,
        AdjectiveSensitivity::Elevated,
        AdjectiveSensitivity::Secret,
    ] {
        let store = Arc::new(new_store()) as Arc<dyn DrawerStore>;
        let estate = Estate::create(store, OwnerCredentials::new("newton"), None)
            .expect("create estate");

        // Capture a drawer with the given sensitivity tier.
        let mut frame = CaptureFrame::new(
            "target content for propose",
            CaptureChannel::Typed,
            "inbox",
            LatticeAnchor::udc("001"),
            "newton",
            "test-model-v1",
        );
        frame.sensitivity = sensitivity;
        let drawer = estate.capture(frame, NOW).expect("capture");

        // Propose against that drawer.
        let proposal = estate
            .propose(ProposeFrame::new(&drawer.id, ProposalKind::MutateDrawer), NOW)
            .expect("propose");

        assert_eq!(
            proposal.adjective_sensitivity(),
            sensitivity,
            "proposal must inherit target sensitivity {:?} (bits 6–11), got {:?}",
            sensitivity,
            proposal.adjective_sensitivity()
        );
    }
}

/// A proposal filed against a Normal (raw 0) target stays Normal even though
/// zero is the default for uninitialised bitmaps — ensuring the stamp path is
/// not accidentally elided for the zero case.
#[test]
fn propose_normal_target_stays_normal() {
    let store = Arc::new(new_store()) as Arc<dyn DrawerStore>;
    let estate = Estate::create(store, OwnerCredentials::new("newton"), None)
        .expect("create estate");

    // Capture a Normal-sensitivity drawer (the default).
    let frame = CaptureFrame::new(
        "normal sensitivity target",
        CaptureChannel::Typed,
        "inbox",
        LatticeAnchor::udc("001"),
        "newton",
        "test-model-v1",
    );
    let drawer = estate.capture(frame, NOW).expect("capture");

    let proposal = estate
        .propose(ProposeFrame::new(&drawer.id, ProposalKind::MutateDrawer), NOW)
        .expect("propose");

    assert_eq!(
        proposal.adjective_sensitivity(),
        AdjectiveSensitivity::Normal,
        "proposal against Normal target must stay Normal, got {:?}",
        proposal.adjective_sensitivity()
    );
}
