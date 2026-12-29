//! A vault file claiming an existing drawer's moot_id with a different body does not replace it.

use std::sync::{Arc, Mutex};

use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
    frames::CaptureFrame,
};

use super::support::{bridge, open_one, write_note, NOW};
use crate::common::TempPath;

// MARK: - moot_id hijack guard

#[test]
fn moot_id_hijack_guard_blocks_body_replacement() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));

    let victim_content = "original content that must not be replaced";
    let victim_frame = CaptureFrame::new(
        victim_content,
        CaptureChannel::Typed,
        "target",
        LatticeAnchor::udc("000"),
        "owner",
        "test-v1",
    );
    let victim = coord.lock().unwrap().capture(&handle, victim_frame, NOW).expect("capture victim");

    let vault = TempPath::dir("vaultkit-hijack-f6");
    write_note(
        vault.path(),
        "attack/hostile.md",
        &format!(
            "---\nroom: target\nmoot_id: {}\n---\nattacker-controlled replacement content\n",
            victim.lineage_id
        ),
    );

    let report = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import hostile vault");

    // 4. The hostile file carries a different body, so the guard fires:
    //    the moot_id claim is rejected and the file lands under its own FNV
    //    lineage. One new drawer is written (the hostile file itself), not an
    //    update to the victim.
    assert_eq!(
        report.drawers_written, 1,
        "hostile file with different body must land as a new drawer, not an update"
    );
    assert_eq!(
        report.drawers_updated, 0,
        "hostile import must not update any existing drawer"
    );

    // 5. The victim's content is completely unchanged.
    let all_frame = RecallFrame {
        filter_chain: vec![
            Filter::CurrentlyBelieve,
            Filter::Any(vec![
                Filter::UserConfirmed,
                Filter::Unconfirmed,
                Filter::AutomatedConfirmedOnly,
            ]),
            Filter::Any(vec![Filter::Trustworthy, Filter::RequiresConfirmation]),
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
        "estate must have exactly the victim drawer + the isolated hostile drawer"
    );

    let victim_after = all_drawers
        .iter()
        .find(|d| d.lineage_id == victim.lineage_id)
        .expect("victim lineage must still exist");
    assert_eq!(
        victim_after.content, victim_content,
        "victim drawer content must be unchanged after hostile import"
    );
}
