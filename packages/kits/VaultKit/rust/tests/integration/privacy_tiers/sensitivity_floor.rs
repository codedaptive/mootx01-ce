//! The sensitivity floor: a re-import may raise a drawer's sensitivity, never lower it.

use std::sync::{Arc, Mutex};

use locus_kit::{
    adjectives::AdjectiveSensitivity,
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
    frames::CaptureFrame,
};
use vault_kit::VaultExportScope;

use super::support::{all_markdown, bridge, open_one, temp_vault, write_note, NOW};

// MARK: - Supersession-downgrade defense (sensitivity floor)

#[test]
fn reimport_cannot_downgrade_sensitivity() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let mut frame = CaptureFrame::new(
        "a restricted secret kept private",
        CaptureChannel::Typed,
        "tiers",
        LatticeAnchor::udc("000"),
        "owner",
        "test-v1",
    );
    frame.sensitivity = AdjectiveSensitivity::Restricted;
    let drawer = coord.lock().unwrap().capture(&handle, frame, NOW).expect("capture");

    let vault = temp_vault("attack");
    write_note(
        vault.path(),
        "tiers/attack.md",
        &format!(
            "---\nroom: tiers\nmoot_id: {}\nsensitivity: normal\n---\na restricted secret kept private\n",
            drawer.lineage_id
        ),
    );

    bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import");

    // The floor held: the drawer is still Restricted, not Normal.
    let frame = RecallFrame {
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
    let drawers = coord.lock().unwrap().recall(&handle, frame, NOW).expect("recall");
    let survivor = drawers
        .iter()
        .find(|d| d.lineage_id == drawer.lineage_id)
        .expect("drawer survives");
    assert_eq!(
        survivor.adjective_sensitivity(),
        AdjectiveSensitivity::Restricted
    );

    let export_vault = temp_vault("attack-export");
    let report = bridge(&coord)
        .export(&handle, export_vault.path(), NOW, VaultExportScope::Believed, None)
        .expect("export");
    assert_eq!(report.excluded_private_tier, 1);
    assert!(!all_markdown(export_vault.path()).contains("a restricted secret kept private"));
}

#[test]
fn reimport_may_raise_sensitivity() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let mut frame = CaptureFrame::new(
        "started normal, becomes secret",
        CaptureChannel::Typed,
        "tiers",
        LatticeAnchor::udc("000"),
        "owner",
        "test-v1",
    );
    frame.sensitivity = AdjectiveSensitivity::Normal;
    let drawer = coord.lock().unwrap().capture(&handle, frame, NOW).expect("capture");

    let vault = temp_vault("raise");
    write_note(
        vault.path(),
        "tiers/raise.md",
        &format!(
            "---\nroom: tiers\nmoot_id: {}\nsensitivity: secret\n---\nstarted normal, becomes secret\n",
            drawer.lineage_id
        ),
    );

    bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import");

    let frame = RecallFrame {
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
    let drawers = coord.lock().unwrap().recall(&handle, frame, NOW).expect("recall");
    let survivor = drawers
        .iter()
        .find(|d| d.lineage_id == drawer.lineage_id)
        .expect("drawer survives");
    assert_eq!(
        survivor.adjective_sensitivity(),
        AdjectiveSensitivity::Secret
    );
}
