// codechi:test rit
// GroundedSynthesis provenance gate: the public-capture admission rule (fail-closed
// sensitivity decode, only normal and elevated admitted), and the gated entry
// point dropping restricted rows before projection.
use crate::grounded_synthesis::public_capture_provenance::public_capture_provenance;
use crate::grounded_synthesis::support::{NOW, empty_names, unconfirmed};
use crate::grounded_synthesis::{run_grounded_synthesis, run_grounded_synthesis_with_provenance_gate};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::provenance::Sensitivity;
use neuron_kit::RecallFrameTuning;
use std::sync::Arc;

#[test]
fn public_provenance_gate_fails_closed() {
    // (label, provenance word, admitted?). Bits 30..36 carry sensitivity;
    // enrichment bits above 35 must not affect admission.
    let rows: [(&str, i64, bool); 8] = [
        ("normal", 0_i64 << 30, true),
        ("elevated", 16_i64 << 30, true),
        ("elevated with enrichment bits", (16_i64 << 30) | (2_i64 << 36), true),
        ("restricted", 32_i64 << 30, false),
        ("secret", 48_i64 << 30, false),
        ("undeclared raw 8", 8_i64 << 30, false),
        ("undeclared raw 63", 63_i64 << 30, false),
        ("out-of-scale word -1", -1_i64, false),
    ];
    for (label, provenance, expected) in rows {
        assert_eq!(
            public_capture_provenance(provenance),
            expected,
            "row {label}: provenance {provenance:#x}"
        );
    }
}

// GS-6b: twin of the Swift test "provenance-restricted rows absent when
// excludeProvenanceSensitive enabled". Two captured rows: one Normal, one
// with provenance sensitivity Restricted (raw 32 in bits 30..36).
//
// The ungated entry point recalls both rows, so drawer_count == 2 is the
// control: it shows the restricted row reaches synthesis unless the gate
// removes it. The gated entry point must drop it before projection, so
// drawer_count and ranked_ids both exclude it.
//
// key_insights is only checked on the gated run, and not for the restricted
// token on the ungated run. make_key_insights already drops that line, so an
// ungated negative would pass with or without the gate. The count and the
// ranked id are what catch a missing gate.
#[test]
fn gs6_provenance_gate_excludes_restricted_rows() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();

    let normal_frame = CaptureFrame::new(
        "classified aardvark synthesis normaltoken",
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    coord.capture(&h, normal_frame, NOW).unwrap();

    let mut restricted_frame = CaptureFrame::new(
        "classified aardvark synthesis restrictedtoken",
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    restricted_frame.provenance_sensitivity = Sensitivity::Restricted;
    let restricted = coord.capture(&h, restricted_frame, NOW).unwrap();
    let restricted_id = restricted.id.clone();
    assert_eq!(
        (restricted.provenance >> 30) & 0x3f,
        32,
        "Restricted provenance must encode as raw 32 in bits 30..36"
    );

    let ungated = run_grounded_synthesis(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        NOW,
        &empty_names(),
        &[],
        None,
        None,
    )
    .expect("ungated synthesis must succeed");
    assert_eq!(
        ungated.drawer_count, 2,
        "ungated recall must surface both rows; got drawer_count={}",
        ungated.drawer_count
    );

    let gated = run_grounded_synthesis_with_provenance_gate(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        NOW,
        &empty_names(),
        &[],
        None,
        None,
    )
    .expect("gated synthesis must succeed");
    assert_eq!(
        gated.drawer_count, 1,
        "provenance gate must drop the restricted row before projection; got drawer_count={}",
        gated.drawer_count
    );
    assert!(
        !gated.ranked_ids.contains(&restricted_id),
        "restricted row must not appear in ranked_ids; got {:?}",
        gated.ranked_ids
    );
    let insights = gated.context.key_insights.join(" ");
    assert!(
        insights.contains("normaltoken"),
        "normal row must be synthesized; key_insights={insights}"
    );
    assert!(
        !insights.contains("restrictedtoken"),
        "restricted row must not reach key_insights; key_insights={insights}"
    );
}
