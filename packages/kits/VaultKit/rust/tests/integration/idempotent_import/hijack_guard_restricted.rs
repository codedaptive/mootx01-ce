//! The moot_id hijack guard holds for a restricted victim lineage.

use std::sync::{Arc, Mutex};

use locus_kit::{
    adjectives::AdjectiveSensitivity,
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
    frames::CaptureFrame,
};

use super::support::{bridge, open_one, write_note, NOW};
use crate::common::TempPath;

#[test]
fn moot_id_hijack_guard_blocks_body_replacement_on_restricted_lineage() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));

    let victim_content = "restricted content that must never be overwritten by a hostile import";
    let mut victim_frame = CaptureFrame::new(
        victim_content,
        CaptureChannel::Typed,
        "classified",
        LatticeAnchor::udc("000"),
        "owner",
        "test-v1",
    );
    victim_frame.sensitivity = AdjectiveSensitivity::Restricted;
    let victim = coord.lock().unwrap().capture(&handle, victim_frame, NOW).expect("capture restricted victim");

    let vault = TempPath::dir("vaultkit-hijack-restricted");
    write_note(
        vault.path(),
        "attack/restricted-hijack.md",
        &format!(
            "---\nroom: classified\nmoot_id: {}\nsensitivity: restricted\n---\nattacker-controlled replacement content targeting a restricted drawer\n",
            victim.lineage_id
        ),
    );

    let report = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import hostile vault");

    // 4. Guard must have fired: hostile lands as a NEW drawer.
    assert_eq!(
        report.drawers_written, 1,
        "hostile file must land as a new drawer, not an update to the restricted victim"
    );
    assert_eq!(
        report.drawers_updated, 0,
        "hostile import must not update the restricted victim"
    );

    // 5. Victim's content must be unchanged. Include restricted drawers via
    //    SensitivityAtMost(Secret) — the same filter existing_drawer_state uses.
    let all_frame = RecallFrame {
        filter_chain: vec![
            Filter::CurrentlyBelieve,
            Filter::Any(vec![
                Filter::UserConfirmed,
                Filter::Unconfirmed,
                Filter::AutomatedConfirmedOnly,
            ]),
            Filter::Any(vec![Filter::Trustworthy, Filter::RequiresConfirmation]),
            Filter::SensitivityAtMost(AdjectiveSensitivity::Secret),
        ],
        hydration_level: HydrationLevel::Full,
        limit: None,
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let all_drawers = coord.lock().unwrap().recall(&handle, all_frame, NOW).expect("recall all");
    assert_eq!(
        all_drawers.len(), 2,
        "estate must have the restricted victim + the isolated hostile drawer"
    );
    let victim_after = all_drawers
        .iter()
        .find(|d| d.lineage_id == victim.lineage_id)
        .expect("restricted victim lineage must still exist");
    assert_eq!(
        victim_after.content, victim_content,
        "restricted victim drawer content must be unchanged after hostile import"
    );
}
