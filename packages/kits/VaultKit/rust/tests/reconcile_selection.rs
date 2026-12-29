// codechi:test rit
//! Bridge-level gate-equivalence test for `reconcile_selection` and
//! `import_vault_reconciling`.
//!
//! Apply can only import notes the dry-run would have
//! listed, because both paths run one shared `missing_paths` computation.
//! `reconcile_selection` is the dry-run half (selection, no import);
//! `import_vault_reconciling` is the apply half (selection + import).
//! This test verifies they return the identical selection for identical inputs,
//! and that `reconcile_selection` leaves the estate untouched.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle, EncodeSpeed};
use locus_kit::{
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
};
use vault_kit::{DrawerMapping, ObsidianAdapter, VaultBridge};

use crate::common;
use common::TempPath;

/// Fixed operation instant (ms-since-epoch) — same convention as
/// neighbouring VaultKit tests (e.g. `integration/idempotent_import.rs`).
const NOW: i64 = 1_765_000_000_000;

/// Open one in-memory estate. Returns coordinator + handle.
fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coord
        .open(store, OwnerCredentials::new("vaultkit-reconcile-selection-tests"), 0, 100)
        .expect("open estate");
    (coord, handle)
}

/// Recall all currently-believed drawers (active, any confirmation/trust tier).
fn current_drawers(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
) -> Vec<locus_kit::drawer::Drawer> {
    let frame = RecallFrame {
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
        limit: Some(10_000_000),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    coord.recall(handle, frame, NOW).expect("recall")
}

/// Write a minimal Markdown note to `vault/rel`. Creates parent dirs as needed.
fn write_note(vault: &Path, rel: &str, text: &str) {
    let path = vault.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).expect("mkdir");
    std::fs::write(path, text).expect("write note");
}

#[test]
fn reconcile_selection_matches_apply_selected_paths() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));

    let vault_guard = TempPath::dir("vaultkit-reconcile-selection");
    let vault = vault_guard.path();

    // Two foreign notes the estate does not hold, plus one candidate
    // (caller-declared changed path) that is also on disk.
    write_note(vault, "ForeignOne.md", "# Foreign one");
    write_note(vault, "ForeignTwo.md", "# Foreign two");
    write_note(vault, "Changed.md",    "# Changed");

    let all_paths: HashSet<String> =
        ["ForeignOne.md", "ForeignTwo.md", "Changed.md"]
            .iter()
            .map(|s| s.to_string())
            .collect();
    let candidates: HashSet<String> =
        ["Changed.md"].iter().map(|s| s.to_string()).collect();

    let surfaced = {
        let bridge = VaultBridge::new(
            Arc::clone(&coord),
            Box::new(ObsidianAdapter::new()),
            DrawerMapping::new("vaultkit-reconcile-selection-tests", "test-v1"),
        );
        bridge
            .reconcile_selection(&all_paths, &candidates, &handle, NOW)
            .expect("reconcile_selection must succeed on empty estate")
    };

    // reconcile_selection must equal all three paths (empty estate → every
    // non-candidate path is missing; candidates ∪ missing == all_paths).
    assert_eq!(
        surfaced, all_paths,
        "empty estate: candidates ∪ missing must be every vault path; got {:?}",
        surfaced
    );

    let after_dry_run = current_drawers(&coord.lock().unwrap(), &handle);
    assert!(
        after_dry_run.is_empty(),
        "reconcile_selection must import nothing; estate must remain empty; got {} drawer(s)",
        after_dry_run.len()
    );

    let (report, selected) = {
        let mut bridge = VaultBridge::new(
            Arc::clone(&coord),
            Box::new(ObsidianAdapter::new()),
            DrawerMapping::new("vaultkit-reconcile-selection-tests", "test-v1"),
        );
        bridge
            .import_vault_reconciling(
                vault,
                &all_paths,
                &candidates,
                &handle,
                NOW,
                None,
                EncodeSpeed::Foreground,
            )
            .expect("import_vault_reconciling must succeed")
    };

    assert_eq!(
        selected, surfaced,
        "apply must import exactly the surfaced set; surfaced {:?}, imported {:?}",
        surfaced, selected
    );
    assert_eq!(
        report.drawers_written, 3,
        "all three notes must land in the estate; got drawers_written={}",
        report.drawers_written
    );

    // --- Convergence: estate now holds every path; missing set collapses ---
    //
    // Empty candidates + full estate → missing set is empty → surfaced set empty.
    let empty_candidates: HashSet<String> = HashSet::new();
    let converged = {
        let bridge = VaultBridge::new(
            Arc::clone(&coord),
            Box::new(ObsidianAdapter::new()),
            DrawerMapping::new("vaultkit-reconcile-selection-tests", "test-v1"),
        );
        bridge
            .reconcile_selection(&all_paths, &empty_candidates, &handle, NOW)
            .expect("converged reconcile_selection must succeed")
    };
    assert!(
        converged.is_empty(),
        "estate holds every path; missing set must be empty after import; got {:?}",
        converged
    );
}
