//! Sensitivity read from frontmatter on import, and kept across an export and re-import.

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

// MARK: - Sensitivity passthrough (import + round trip)

#[test]
fn import_preserves_sensitivity_from_frontmatter() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let vault = temp_vault("arrival");
    write_note(
        vault.path(),
        "tiers/arrival.md",
        "---\nroom: tiers\nsensitivity: restricted\n---\nAn arriving private-tier note.\n",
    );

    let report = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import");
    assert_eq!(report.drawers_written, 1);

    // Recall with an explicit sensitivity ceiling so the restricted drawer
    // is visible (the evaluator default would hide it).
    let frame = RecallFrame {
        filter_chain: vec![
            Filter::Unconfirmed,
            Filter::SensitivityAtMost(AdjectiveSensitivity::Secret),
        ],
        hydration_level: HydrationLevel::Full,
        limit: None,
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let drawers = coord.lock().unwrap().recall(&handle, frame, NOW).expect("recall");
    assert_eq!(drawers.len(), 1);
    assert_eq!(
        drawers[0].adjective_sensitivity(),
        AdjectiveSensitivity::Restricted
    );
}

#[test]
fn sensitivity_round_trips_via_frontmatter() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let mut frame = CaptureFrame::new(
        "elevated note",
        CaptureChannel::Typed,
        "tiers",
        LatticeAnchor::udc("000"),
        "tier-tests",
        "test-v1",
    );
    frame.sensitivity = AdjectiveSensitivity::Elevated;
    coord.lock().unwrap().capture(&handle, frame, NOW).expect("capture");

    let vault = temp_vault("roundtrip");
    bridge(&coord)
        .export(&handle, vault.path(), NOW, VaultExportScope::Believed, None)
        .expect("export");
    assert!(all_markdown(vault.path()).contains("sensitivity: elevated"));

    let (coord_b, handle_b) = open_one();
    let coord_b = Arc::new(Mutex::new(coord_b));
    bridge(&coord_b)
        .import_vault(vault.path(), &handle_b, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import");
    let recall_frame = RecallFrame {
        filter_chain: vec![
            Filter::Unconfirmed,
            Filter::SensitivityAtMost(AdjectiveSensitivity::Secret),
        ],
        hydration_level: HydrationLevel::Full,
        limit: None,
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let drawers = coord_b.lock().unwrap().recall(&handle_b, recall_frame, NOW).expect("recall");
    assert_eq!(drawers.len(), 1);
    assert_eq!(
        drawers[0].adjective_sensitivity(),
        AdjectiveSensitivity::Elevated
    );
}
