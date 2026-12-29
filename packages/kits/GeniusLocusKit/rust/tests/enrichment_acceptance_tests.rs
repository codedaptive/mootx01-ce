// codechi:test rit
//! Q-ID-completion acceptance path (cookbook §2.5): the Rust twin of the Swift
//! `EnrichmentAcceptanceTests`. A drawer is staged at enrichment status
//! `qidProposed` (4), the proposal is accepted with a Q-ID through
//! `EstateCoordinator::resolve_enrichment_proposal`, and the drawer is read back.
//!
//! The acceptance wire is two audited writes: the Q-ID lands in the drawer's
//! lattice anchor, and the enrichment-status bits (36-41) flip from qidProposed
//! (4) to qidCompleted (2). No other provenance bit changes.
//!
//! Every `now` is a fixed epoch-millisecond value; nothing here reads a clock.

use std::sync::Arc;

use genius_locus_kit::verbs::lexicon::VerbError;
use genius_locus_kit::{EstateCoordinator, EstateHandle, VerbDispatchError};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::provenance::EnrichmentStatus;

use crate::scratch::ScratchDir;

/// Capture timestamp, epoch milliseconds.
const T0: i64 = 1_800_000_000_000;
/// Acceptance timestamp: sixty seconds after the capture.
const T_ACCEPT: i64 = T0 + 60_000;

/// Enrichment-status field at provenance bits 36-41 (cookbook §2.5).
const STATUS_MASK: i64 = 0x3F << 36;
/// Confidence field at provenance bits 24-29 (cookbook §2.5). 32 is medium.
const CONFIDENCE_MASK: i64 = 0x3F << 24;
const CONFIDENCE_MEDIUM: i64 = 32 << 24;
/// Source-type field at provenance bits 0-5. Value 2 is a gate-legal non-status,
/// non-confidence bit pattern, so the strengthened preservation check has bits to lose.
const SOURCE_TYPE_MASK: i64 = 0x3F;
const SOURCE_TYPE_TWO: i64 = 2;

/// A SQLite-backed estate for one test. The test keeps its own `Arc` to the
/// store so it can stage provenance directly, as the maintenance daemon's
/// completion branch would have left it.
struct Fixture {
    coordinator: EstateCoordinator,
    handle: EstateHandle,
    store: Arc<SqliteDrawerStore>,
    // Declared last so the directory is removed after the store and the
    // coordinator have released their file handles.
    _scratch: ScratchDir,
}

/// Opens a fresh estate in its own scratch directory, then applies the composite
/// schema in the order the fact-qualification commit-state fixture does.
fn open_estate(tag: &str) -> Fixture {
    let scratch = ScratchDir::new(tag);
    let store = Arc::new(
        SqliteDrawerStore::from_path(&scratch.file("estate.sqlite"), T0, None, 5.0)
            .expect("SqliteDrawerStore::from_path must succeed"),
    );
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator
        .open(
            store.clone() as Arc<dyn DrawerStore>,
            OwnerCredentials::new("enrichment-acceptance"),
            0,
            100,
        )
        .expect("coordinator.open must succeed");
    genius_locus_kit::hydration::open_estate_layout(
        store.storage().expect("SQLite estate exposes a storage handle").as_ref(),
    ).expect("estate layout must apply");
    Fixture {
        coordinator,
        handle,
        store,
        _scratch: scratch,
    }
}

/// A capture whose anchor carries a UDC code but NO Q-ID: the shape of a drawer
/// that inference resolved a code for but could not resolve a Q-ID (Mode B).
fn capture_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "enrichment-acceptance",
        LatticeAnchor::udc("510.000"), // code present, no Q-ID
        "enrichment-acceptance",
        "test-model-v1",
    )
}

/// Files one drawer with the UDC-only anchor and returns it.
fn capture(fx: &Fixture, content: &str) -> Drawer {
    fx.coordinator
        .capture(&fx.handle, capture_frame(content), T0)
        .expect("capture must succeed")
}

/// Reads the drawer back through the estate's by-id read path.
fn read_back(fx: &Fixture, row_id: &str) -> Drawer {
    fx.coordinator
        .estate_for(&fx.handle)
        .expect("estate must be open for the read-back")
        .get_drawer(row_id)
        .expect("get_drawer must succeed")
        .expect("drawer must still exist after resolution")
}

#[test]
fn accepted_proposal_resolves_drawer() {
    let fx = open_estate("enrichment-accept");
    let drawer = capture(&fx, "differential geometry");

    // Stage the drawer at the terminal in-workflow state qidProposed (4).
    let staged = (drawer.provenance & !STATUS_MASK)
        | (EnrichmentStatus::QidProposed.raw_value() << 36);
    fx.store
        .mutate_provenance(&drawer.id, staged, "maintenance-daemon", None, T0)
        .expect("staging qidProposed must succeed");

    // Accept the proposal with a human/agent-supplied Q-ID.
    let result = fx.coordinator.resolve_enrichment_proposal(
        &fx.handle,
        &drawer.id,
        "Q42",
        "reviewer-alice",
        T_ACCEPT,
    );
    assert_eq!(result, Ok(()), "accepting an existing qidProposed drawer must succeed");

    let resolved = read_back(&fx, &drawer.id);
    // 1. Anchor update: the Q-ID is now present and the UDC code is preserved.
    assert_eq!(
        resolved.wikidata_qid.as_deref(),
        Some("Q42"),
        "the accepted Q-ID must be written into the drawer's anchor"
    );
    assert_eq!(
        resolved.udc_code, "510.000",
        "the existing UDC code must be preserved"
    );
    // 2. Provenance flip: terminal qidCompleted, not qidProposed.
    assert_eq!(
        resolved.enrichment_status(),
        EnrichmentStatus::QidCompleted,
        "the enrichment status must flip from qidProposed (4) to qidCompleted (2)"
    );
}

#[test]
fn resolution_preserves_other_provenance_bits() {
    let fx = open_estate("enrichment-preserve");
    let drawer = capture(&fx, "topology");

    // Stage qidProposed with the confidence field set to medium, and source_type
    // (bits 0-5) set to 2, a non-status bit outside the confidence field, so the
    // status flip is shown to mask only bits 36-41 and there is a bit to lose.
    // The confidence and source fields are cleared before their values are set,
    // so the vector does not depend on the capture default.
    let staged = (drawer.provenance & !(STATUS_MASK | CONFIDENCE_MASK | SOURCE_TYPE_MASK))
        | (EnrichmentStatus::QidProposed.raw_value() << 36)
        | CONFIDENCE_MEDIUM
        | SOURCE_TYPE_TWO;
    fx.store
        .mutate_provenance(&drawer.id, staged, "maintenance-daemon", None, T0)
        .expect("staging qidProposed must succeed");

    let result = fx.coordinator.resolve_enrichment_proposal(
        &fx.handle,
        &drawer.id,
        "Q43229",
        "reviewer-bob",
        T_ACCEPT,
    );
    assert_eq!(result, Ok(()), "accepting an existing qidProposed drawer must succeed");

    let resolved = read_back(&fx, &drawer.id);
    assert_eq!(
        (resolved.provenance & STATUS_MASK) >> 36,
        EnrichmentStatus::QidCompleted.raw_value(),
        "bits 36-41 must read qidCompleted (2) after acceptance"
    );
    assert_eq!(
        resolved.provenance & CONFIDENCE_MASK,
        CONFIDENCE_MEDIUM,
        "the unrelated confidence bits (24-29) must survive the status flip"
    );
    assert_eq!(
        resolved.provenance & !STATUS_MASK,
        staged & !STATUS_MASK,
        "every non-status provenance bit must survive the status flip, not only 24-29"
    );
}

#[test]
fn resolving_absent_drawer_throws() {
    let fx = open_estate("enrichment-absent");

    let result = fx.coordinator.resolve_enrichment_proposal(
        &fx.handle,
        "does-not-exist",
        "Q1",
        "reviewer",
        T_ACCEPT,
    );
    assert!(
        matches!(
            result,
            Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { .. }))
        ),
        "resolving an absent drawer must fail with UnderlyingEstateFailure, not complete silently; got {result:?}"
    );
}

#[test]
fn resolving_on_stale_handle_returns_estate_not_open() {
    let mut fx = open_estate("enrichment-stale");
    fx.coordinator
        .close(&fx.handle)
        .expect("closing the estate must succeed");

    let result = fx.coordinator.resolve_enrichment_proposal(
        &fx.handle,
        "any-row",
        "Q1",
        "reviewer",
        T_ACCEPT,
    );
    assert!(
        matches!(result, Err(VerbDispatchError::EstateNotOpen { .. })),
        "a stale handle must fail with EstateNotOpen before any row lookup; got {result:?}"
    );
}
