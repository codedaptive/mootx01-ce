// codechi:test rit
//! Regression test: export 60 believed drawers, exceeding the coordinator's
//! default recall limit of 50, and check the exported NoteIR count.
//!
//! `DrawerMapping::export` requests an explicit limit of 10,000,000 rather
//! than leaving the recall limit unset; the explicit limit is still a bound.

use std::sync::Arc;

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    dataset_handle::IMPORT_EMBEDDING_MODEL_ID,
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
};
use vault_kit::{DrawerMapping, VaultExportScope};

const NOW: i64 = 1_700_000_000_000; // 2023-11-14 ms-since-epoch

/// Open one in-memory estate.
fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coord
        .open(store, OwnerCredentials::new("vaultkit-export-cap-test"), 0, 100)
        .expect("open");
    (coord, handle)
}

/// Minimal `CaptureFrame` that satisfies I-5 (all five fields non-empty).
fn cap_frame(i: usize) -> CaptureFrame {
    CaptureFrame::new(
        format!("Drawer {i}: synthetic content for the VK-EXPORT-FIX regression test."),
        CaptureChannel::ImportedFile,
        "export-regression",
        LatticeAnchor::udc("000"),
        "vaultkit-test",
        IMPORT_EMBEDDING_MODEL_ID,
    )
}

/// Count believed drawers with a large explicit limit to verify the test's
/// substrate state without the default 50-cap.
fn recall_all_believed(coord: &EstateCoordinator, handle: &EstateHandle) -> usize {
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
        hydration_level: HydrationLevel::BitmapOnly,
        // Use a very large explicit limit to bypass the GLK coordinator's
        // `frame.limit.unwrap_or(50)` default (EstateCoordinator::recall caps an
        // unset limit at 50). This limit covers the 60 test drawers.
        limit: Some(10_000_000),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    coord
        .recall(handle, frame, NOW)
        .expect("recall all believed")
        .len()
}

// MARK: - Bricked-estate detection

/// Export of a genuinely empty estate must succeed with 0 notes, not return
/// an `ExportBrickedEstate` error. An empty estate has zero drawer rows in
/// storage so the two-step bricked check (COUNT(*) = 0) short-circuits.
#[test]
fn export_of_genuinely_empty_estate_returns_zero_notes_not_bricked_error() {
    let (coord, handle) = open_one();
    // No drawers captured — the estate is genuinely empty.
    let mapping = DrawerMapping::default();
    let result = mapping.export(&coord, &handle, NOW, VaultExportScope::Believed);
    let projection = result.expect("empty estate export must not return an error");
    assert_eq!(
        projection.notes.len(),
        0,
        "genuinely empty estate must export 0 notes"
    );
}

// MARK: - Export cap regression

/// Regression test: export an estate with 60 believed drawers and assert
/// that the NoteIR count matches the recalled drawer count.
///
/// Checks that the export's explicit limit exceeds the coordinator's
/// default cap of 50 for this estate.
// slow: end-to-end product validation
#[test]
fn export_returns_all_drawers_exceeding_default_cap() {
    let (mut coord, handle) = open_one();
    let target_count = 60;

    // Batch-capture 60 believed drawers row-only; export needs no encoded index.
    coord
        .capture_batch(&handle, (0..target_count).map(cap_frame).collect(), NOW)
        .expect("capture batch");

    // Precondition: verify 60 drawers are in the estate.
    let believed_count = recall_all_believed(&coord, &handle);
    assert_eq!(
        believed_count, target_count,
        "precondition: {target_count} believed drawers must be captured; got {believed_count}"
    );

    // Export passes an explicit limit of 10_000_000 to bypass the default 50-cap.
    let mapping = DrawerMapping::default();
    let notes = mapping
        .export(&coord, &handle, NOW, VaultExportScope::Believed)
        .expect("export")
        .notes;

    // The export count must match the 60 believed drawers recalled above.
    assert_eq!(
        notes.len(),
        believed_count,
        "export must return all {believed_count} believed drawers; got {} (50-cap defect if <60)",
        notes.len()
    );
}
