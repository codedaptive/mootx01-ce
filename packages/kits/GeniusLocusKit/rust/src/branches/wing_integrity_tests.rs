// codechi:test rit
// wing_integrity_tests.rs — branch re-capture preserves each row's wing,
// exportability and vault-class bit through derive, promote and merge.
// Over 150 lines: the tests of branch re-capture preserving each row's wing, exportability and vault-class bit; the conversion splits a test file only past 300 lines.

use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;

use crate::coordinator::EstateCoordinator;

use super::test_support::{all_frame, coord_with_parent, coord_with_wing_row, recall_in_wing, NOW};

// BR-WI-1: derive preserves wing.
//
// A row captured into the parent in "User Canon" must appear in the
// branch's "User Canon" wing after glk_derive_branch.
#[test]
// slow: the coordinator capture path writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn br_wi1_derive_preserves_wing() {
    let (mut coord, handle) = coord_with_wing_row("User Canon", "study", "wing-tagged-derive");

    let bid = coord.glk_derive_branch("wing-derive-branch", &handle, NOW).unwrap();
    let branch = coord.branch_handle_for(bid).unwrap();

    // Recall from branch using InWing filter: the row must appear.
    let mut frame = RecallFrame::new(vec![
        Filter::Unconfirmed,
        Filter::InWing("User Canon".to_owned()),
    ]);
    frame.hydration_level = HydrationLevel::Full;
    let wing_rows: Vec<_> = branch
        .recall_with(frame, NOW)
        .into_iter()
        .filter(|r| r.content == "wing-tagged-derive")
        .collect();
    assert_eq!(
        wing_rows.len(),
        1,
        "derived branch row must be in 'User Canon' wing — wing was dropped before this fix"
    );
}

// BR-WI-2: promote preserves wing.
//
// A row captured directly into the branch (post-derivation) in "User Canon"
// must land in "User Canon" in the parent estate after glk_promote_branch.
#[test]
// slow: the coordinator capture path writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn br_wi2_promote_preserves_wing() {
    let (mut coord, handle) = coord_with_wing_row("default-wing", "study", "seed");

    let bid = coord.glk_derive_branch("wing-promote-branch", &handle, NOW).unwrap();

    // Capture a wing-tagged row into the branch (post-derivation → new row).
    let mut frame = CaptureFrame::new(
        "branch-wing-tagged-promote",
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("000"),
        "agent",
        "test-v1",
    );
    frame.wing = Some("User Canon".to_owned());
    coord
        .branch_handle_for(bid)
        .unwrap()
        .capture(frame, NOW)
        .unwrap();

    // Promote: the wing-tagged row should land in "User Canon" in the parent.
    coord.glk_promote_branch(bid, &handle, NOW).unwrap();

    let parent_wing_rows = recall_in_wing(&coord, &handle, "User Canon");
    assert!(
        parent_wing_rows.iter().any(|r| r.content == "branch-wing-tagged-promote"),
        "promoted branch row must land in 'User Canon' wing — wing was dropped before this fix"
    );
}

// BR-WI-3: derive preserves exportability.
//
// A born-public row must remain public after derivation. Silently
// re-privatizing it would break recall filters scoped to exportable content.
#[test]
// slow: the coordinator capture path writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn br_wi3_derive_preserves_exportability() {
    use locus_kit::adjectives::AdjectiveExportability;

    let (mut coord, handle) = {
        let mut c = EstateCoordinator::new();
        let store: Arc<dyn DrawerStore> =
            Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
        let h = c
            .open(store, OwnerCredentials::new("exp-owner"), 0, 100)
            .unwrap();
        let mut f = CaptureFrame::new(
            "born-public-content",
            CaptureChannel::Typed,
            "pub-room",
            LatticeAnchor::udc("000"),
            "agent",
            "test-v1",
        );
        f.exportability = AdjectiveExportability::Public;
        c.capture(&h, f, NOW).unwrap();
        (c, h)
    };

    let bid = coord.glk_derive_branch("exportability-branch", &handle, NOW).unwrap();
    let branch = coord.branch_handle_for(bid).unwrap();

    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    let rows = branch.recall_with(frame, NOW);
    let row = rows
        .iter()
        .find(|r| r.content == "born-public-content")
        .expect("must find born-public row in branch");
    assert_eq!(
        row.exportability(),
        AdjectiveExportability::Public,
        "exportability must be preserved on derive — born-public row went private before fix"
    );
}

// Ruling V1 A: the vault-class bit 30 survives every copy, branch derive,
// merge and promote, through `capture_frame_from`.
#[test]
// slow: the coordinator capture path writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn derive_merge_and_promote_keep_the_vault_class_bit() {
    use locus_kit::drawer_operational::DrawerFeatureFlags as Flags;
    let vault = |content: &str| {
        let mut frame = CaptureFrame::new(content, CaptureChannel::ImportedFile, "study", LatticeAnchor::udc("0"), "vault-author", "test-v1");
        frame.feature_flags = Flags::IS_VAULT_CLASS | Flags::HAS_LINKS;
        frame
    };
    let (mut coord, h) = coord_with_parent(&[]);
    coord.capture(&h, vault("parent vault note"), NOW).unwrap();

    // Derive: the branch copy keeps bit 30 and the feature flags.
    let bid = coord.glk_derive_branch("vault-derive", &h, NOW).unwrap();
    let copy = coord.branch_handle_for(bid).unwrap().recall_with(all_frame(), NOW).into_iter()
        .find(|d| d.content == "parent vault note").expect("derived copy");
    assert!(copy.is_vault_class() && copy.has_feature_flag(Flags::HAS_LINKS));

    // Merge: a vault drawer captured in the branch lands in the parent marked.
    let picked = coord.branch_handle_for(bid).unwrap().capture(vault("merged vault note"), NOW).unwrap().id;
    coord.glk_merge_drawers(&[picked], bid, &h, NOW).unwrap();
    // Promote: a second branch's vault drawer lands in the parent marked.
    let promoted = coord.glk_derive_branch("vault-promote", &h, NOW).unwrap();
    coord.branch_handle_for(promoted).unwrap().capture(vault("promoted vault note"), NOW).unwrap();
    coord.glk_promote_branch(promoted, &h, NOW).unwrap();

    let parent = coord.recall(&h, all_frame(), NOW).unwrap();
    for content in ["merged vault note", "promoted vault note"] {
        let row = parent.iter().find(|d| d.content == content).expect(content);
        assert!(row.is_vault_class(), "{content} keeps bit 30");
        assert_eq!(row.operational_bitmap & Flags::IS_LOCKED_ZONE, 0, "{content}: bit 18 is never set");
    }
}
