// codechi:test rit
use super::support::*;

#[test]
fn capture_born_public_exportability_public() {
    use substrate_kernel::bit_field;
    use crate::adjectives::AdjectiveExportability;
    use crate::drawer_operational::CaptureChannel;
    use crate::estate_types::LatticeAnchor;
    let estate = make_estate();
    let mut frame = CaptureFrame::new(
        "born public",
        CaptureChannel::Typed,
        "r",
        LatticeAnchor::udc("5"),
        "alice",
        "test-v1",
    );
    frame.exportability = AdjectiveExportability::Public;
    // Use a distinct timestamp so InMemory store doesn't collide with basic_capture.
    let drawer = estate.capture(frame, 1_700_000_099).unwrap();
    // Read back via bits 12–17 (exportability window, cookbook §2.3).
    let exp = AdjectiveExportability::from_raw(
        bit_field::extract_field(drawer.adjective_bitmap, 12, 6)
    );
    assert_eq!(exp, AdjectiveExportability::Public,
        "a drawer captured with exportability=Public should be born public");
}

#[test]
fn filter_exportable_returns_public_drawers_not_private() {
    use substrate_kernel::bit_field;
    use crate::adjectives::AdjectiveExportability;
    use crate::drawer_operational::CaptureChannel;
    use crate::estate_types::LatticeAnchor;
    let estate = make_estate();

    // Capture a private drawer (default); verify bits 12–17 are Private.
    let private_drawer = basic_capture(&estate, "private content", "r");
    assert_eq!(
        AdjectiveExportability::from_raw(bit_field::extract_field(private_drawer.adjective_bitmap, 12, 6)),
        AdjectiveExportability::Private
    );

    // Capture a born-public drawer.
    let mut pub_frame = CaptureFrame::new(
        "public content",
        CaptureChannel::Typed,
        "r",
        LatticeAnchor::udc("5"),
        "alice",
        "test-v1",
    );
    pub_frame.exportability = AdjectiveExportability::Public;
    let public_drawer = estate.capture(pub_frame, 1_700_000_050).unwrap();
    assert_eq!(
        AdjectiveExportability::from_raw(bit_field::extract_field(public_drawer.adjective_bitmap, 12, 6)),
        AdjectiveExportability::Public
    );

    // Explicit filter chain: bypasses default provenance/trust insertion
    // so captured test drawers (unconfirmed by default) are not excluded
    // for the wrong reason — the chain itself governs who passes.
    let chain = vec![
        Filter::CurrentlyBelieve,
        Filter::UserConfirmed,
        Filter::Trustworthy,
        Filter::SensitivityAtMost(crate::adjectives::AdjectiveSensitivity::Secret),
        Filter::Exportable,
    ];
    // Confirm the public drawer so it satisfies UserConfirmed; the private
    // drawer remains unconfirmed and will be excluded both by UserConfirmed
    // and by Exportable.
    estate.mutate_at(&public_drawer.id, MutationKind::Confirm, None, MUTATE_NOW).unwrap();

    let stream = estate.recall(RecallFrame::new(chain), 1_700_000_060);
    let rows = stream.collect_all();
    let ids: Vec<&str> = rows.iter().map(|d| d.id.as_str()).collect();

    assert!(
        ids.contains(&public_drawer.id.as_str()),
        "filter:Exportable must include the confirmed public drawer"
    );
    assert!(
        !ids.contains(&private_drawer.id.as_str()),
        "filter:Exportable must exclude the private drawer"
    );
}

#[test]
fn mutate_to_public_then_filter_exportable_roundtrip() {
    use substrate_kernel::bit_field;
    use crate::adjectives::AdjectiveExportability;
    let estate = make_estate();
    let drawer = basic_capture(&estate, "roundtrip target", "r");
    // Confirm the drawer so it satisfies UserConfirmed in the filter chain.
    estate.mutate_at(&drawer.id, MutationKind::Confirm, None, MUTATE_NOW).unwrap();
    // Verify born Private.
    assert_eq!(
        AdjectiveExportability::from_raw(bit_field::extract_field(drawer.adjective_bitmap, 12, 6)),
        AdjectiveExportability::Private
    );

    // Explicit filter chain: avoids default insertion; Exportable is the gate
    // under test.
    let exportable_chain = || vec![
        Filter::CurrentlyBelieve,
        Filter::UserConfirmed,
        Filter::Trustworthy,
        Filter::SensitivityAtMost(crate::adjectives::AdjectiveSensitivity::Secret),
        Filter::Exportable,
    ];

    // Before mutation: filter:Exportable must return empty.
    let empty = estate.recall(RecallFrame::new(exportable_chain()), 1_700_000_010).collect_all();
    assert!(empty.is_empty(), "before mutation, filter:Exportable must return empty");

    // Mutate to Public.
    estate
        .mutate_at(
            &drawer.id,
            MutationKind::CorrectExportability(AdjectiveExportability::Public),
            None,
            MUTATE_NOW,
        )
        .unwrap();

    // After mutation: filter:Exportable must return the drawer.
    let public_rows = estate.recall(RecallFrame::new(exportable_chain()), 1_700_000_020).collect_all();
    assert!(
        public_rows.iter().any(|d| d.id == drawer.id),
        "after CorrectExportability(Public), filter:Exportable must return the drawer"
    );

    // Mutate back to Private.
    estate
        .mutate_at(
            &drawer.id,
            MutationKind::CorrectExportability(AdjectiveExportability::Private),
            None,
            MUTATE_NOW,
        )
        .unwrap();

    // After lowering: filter:Exportable must return empty again.
    let private_rows = estate.recall(RecallFrame::new(exportable_chain()), 1_700_000_030).collect_all();
    assert!(
        private_rows.is_empty(),
        "after re-lowering to Private, filter:Exportable must return empty"
    );
}
