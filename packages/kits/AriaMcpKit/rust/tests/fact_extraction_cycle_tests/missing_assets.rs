// codechi:test rit
//! `build_fact_extraction_cycle` without model assets: no cycle and no
//! registered extractor, with the setting Off and with it On.

use std::sync::Arc;

use aria_mcp::{build_fact_extraction_cycle, estate_registry::EstateRegistry};
use genius_locus_kit::{EstateCoordinator, EstatePreferenceKey, EstatePreferenceValue};

use crate::scratch::ScratchDir;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Open an in-memory estate (seven seeded charter drawers) and return (coord, handle).
fn open_estate() -> (
    Arc<std::sync::Mutex<EstateCoordinator>>,
    genius_locus_kit::EstateHandle,
) {
    let registry = EstateRegistry::new_inmemory();
    (registry.coord, registry.default.handle)
}

/// Write a minimal config.json into `dir` that does NOT contain a
/// `fact_extraction` block (all four paths are absent).
fn write_no_fact_extraction_config(dir: &std::path::Path) {
    std::fs::write(dir.join("config.json"), r#"{"daemon":{}}"#).expect("write config.json");
}

// ---------------------------------------------------------------------------
// Setting Off + unavailable assets → no cycle or activation
//
// Calls `build_fact_extraction_cycle` directly — the real production function.
// ---------------------------------------------------------------------------

/// The production builder returns no cycle without provider assets.
/// Live Off-to-On behavior with an available extractor is tested separately.
#[test]
fn fact_extraction_cycle_is_none_without_assets_while_off() {
    let (coord, handle) = open_estate();

    // Provision the estate with Off.
    {
        let coord_guard = coord.lock().unwrap();
        coord_guard
            .provision_preference(
                &handle,
                EstatePreferenceKey::FactExtraction,
                EstatePreferenceValue::Off,
                0,
            )
            .expect("provision Off");
    }

    // Omit model configuration; the builder must leave the provider inactive.
    let scratch = ScratchDir::new("aria-fec-off");
    write_no_fact_extraction_config(scratch.path());

    let cycle = build_fact_extraction_cycle(&coord, handle, Some(scratch.path()), None);

    assert!(
        cycle.is_none(),
        "missing assets must produce None; got Some(cycle)"
    );

    // Confirm no extractor was registered on the coordinator.
    let coord_guard = coord.lock().unwrap();
    assert!(
        coord_guard.registered_fact_extractor(&handle).is_none(),
        "no extractor must be registered when setting is Off"
    );
}

// ---------------------------------------------------------------------------
// Setting On + no config paths → None
//
// Calls `build_fact_extraction_cycle` with On and a scratch config.json that
// carries no fact_extraction block. This is the common field case — most
// installs have no model on disk.
// ---------------------------------------------------------------------------

/// When the estate setting is On but config.json contains no
/// `fact_extraction` block, `build_fact_extraction_cycle` returns `None` and
/// does not activate any extractor.
///
/// Goes red when: `build_fact_extraction_cycle` does not check for missing
/// config paths before calling the seam, or calls `activate_and_build_extraction_cycle`
/// even when one or more required paths are absent from config.json.
#[test]
fn build_fact_extraction_cycle_is_none_when_setting_on_and_no_config_paths() {
    let (coord, handle) = open_estate();

    // Provision On explicitly (the default reads Off): the config-path check must fire, not the Off check.
    {
        let coord_guard = coord.lock().unwrap();
        coord_guard
            .provision_preference(
                &handle,
                EstatePreferenceKey::FactExtraction,
                EstatePreferenceValue::On,
                0,
            )
            .expect("provision On");
    }

    let scratch = ScratchDir::new("aria-fec-noconfig");
    // Config.json exists but has no fact_extraction paths — the common install.
    write_no_fact_extraction_config(scratch.path());

    let cycle = build_fact_extraction_cycle(&coord, handle, Some(scratch.path()), None);

    assert!(
        cycle.is_none(),
        "On + missing config paths must produce None; got Some(cycle)"
    );

    // No extractor registered — the daemon runs without signal 14.
    let coord_guard = coord.lock().unwrap();
    assert!(
        coord_guard.registered_fact_extractor(&handle).is_none(),
        "no extractor must be registered when config paths are absent"
    );
}
