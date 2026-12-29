//! Live scratch-pump integration test.
//!
//! A module of the integration program (`tests/integration/main.rs`). Ignored by default
//! with `#[ignore]`, so a GROUP=integration run reports it ignored.
//! It pumps a small real estate into a SCRATCH MemPalace palace under a fresh
//! OS temp directory (via `MEMPALACE_PALACE_PATH`) — NEVER the real
//! `~/.mempalace` palace — and verifies every item landed by fetching it back
//! with `get_drawer` by the assigned drawer id. The palace and knowledge graph
//! go to the scratch dir, but `mempalace-mcp` always appends to the real
//! `~/.mempalace/wal`, so an explicit `--ignored` run writes there.
//!
//! Run it explicitly:
//!     make test-one DIR=packages/kits/VaultKit/rust GROUP=integration CARGO_TEST_ARGS="--test integration palace_pump_live:: -- --ignored --nocapture"
//!
//! An explicit run fails if `mempalace-mcp` is not on PATH.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    adjectives::AdjectiveSensitivity,
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use vault_kit::{
    CheckpointQueue, McpStdioClient, PalacePump, VaultExportScope,
};

use crate::common;
use common::TempPath;

const NOW: i64 = 1_765_000_000_000;

/// Locate a `mempalace-mcp` binary on PATH.
fn which_mempalace() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("PATH") {
        for dir in path.split(':') {
            let candidate = PathBuf::from(dir).join("mempalace-mcp");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

fn open_estate() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coord
        .open(store, OwnerCredentials::new("mp-pump-live"), 0, 100)
        .expect("open");
    (coord, handle)
}

/// Capture a small estate with hierarchy + a non-default sensitivity so the
/// pump exercises wing/room derivation and the full data model.
fn capture_small_estate(coord: &EstateCoordinator, handle: &EstateHandle) {
    let notes = [
        ("research/chem", "Benzene is an aromatic ring.", AdjectiveSensitivity::Normal),
        ("research/bio", "Mitochondria are the powerhouse.", AdjectiveSensitivity::Elevated),
        ("journal", "Today the pump shipped.", AdjectiveSensitivity::Restricted),
    ];
    for (room, content, sensitivity) in notes {
        let mut frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            room,
            LatticeAnchor::udc("000"),
            "mp-pump-live",
            "test-v1",
        );
        frame.sensitivity = sensitivity;
        coord.capture(handle, frame, NOW).expect("capture");
    }
}

#[test]
#[ignore = "live: spawns mempalace-mcp against a scratch palace; run with -- --ignored and mempalace-mcp on PATH"]
fn live_pump_to_scratch_palace_verifies_every_item() {
    assert!(
        which_mempalace().is_some(),
        "mempalace-mcp must be on PATH for the live scratch-palace pump test"
    );

    // SCRATCH palace under the OS temp directory, never the real ~/.mempalace palace.
    let scratch_guard = TempPath::dir("mp-pump-rust");
    let scratch = scratch_guard.path();
    let palace = scratch.join("palace");
    let queue_root = scratch.join("queue");
    std::fs::create_dir_all(&palace).expect("mkdir scratch palace");

    let (coord, handle) = open_estate();
    capture_small_estate(&coord, &handle);

    // Pass the palace path as both an argument and an environment variable.
    // The explicit argv vector avoids interpreting path metacharacters in a shell.
    let palace_str = palace.to_string_lossy();
    let mut client = McpStdioClient::connect(
        "mempalace-mcp",
        &["--palace", &palace_str],
        &[("MEMPALACE_PALACE_PATH", &palace_str)],
    )
    .expect("connect to scratch mempalace");
    let mut queue = CheckpointQueue::mount(&queue_root).expect("mount checkpoint queue");
    let pump = PalacePump::new(Duration::from_millis(0));

    let result = pump
        .run(
            &mut client,
            &mut queue,
            &coord,
            &handle,
            VaultExportScope::BelievedIncludingPrivate,
            NOW,
        )
        .expect("pump run");

    // All three notes wrote and verified by get_drawer round-trip.
    assert_eq!(result.items.len(), 3, "all notes pumped");
    assert_eq!(result.failed_count(), 0, "no write failures");
    assert_eq!(result.verified_count(), 3, "every item verified by get_drawer");
    for item in &result.items {
        assert!(item.drawer_id.is_some(), "{} got a drawer id", item.source_key);
        assert!(item.verified, "{} verified", item.source_key);
    }
}
