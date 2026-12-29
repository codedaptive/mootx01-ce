// estate_dreaming_reader.rs
//
// Production adapter that implements `DreamingSubstrateReader` over a
// GeniusLocusKit estate handle. Pending dreaming-queue windows are drained
// through the GLK coordinator's `drain_dreaming_items`; the drained windows
// are the only candidate source for the dreaming cycle.
//
// Architecture note: `EstateDreamingReader`
// lives in NeuronKit because it needs to implement `DreamingSubstrateReader`
// (declared in `dreaming_cycle/dreaming_substrate_reader.rs`) AND call genius_locus_kit
// coordinator methods. NeuronKit already depends on both; genius_locus_kit does not
// depend on neuron_kit, so there is no circular dependency.
//
// B-1 compliance: all estate reads route through genius_locus_kit's
// EstateCoordinator surface — no direct locus_kit storage calls. The
// `locus_kit::tunnel::Tunnel` rows it holds are the values the coordinator's
// `all_tunnels` verb returns.

mod estate_dreaming_reader_impl;
mod dreaming_substrate_reader_for_estate_dreaming_reader;

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::tunnel::Tunnel;
use crate::dreaming_cycle::{
    DreamingTunnelItem, RecallTraceItem as CycleRecallTraceItem, TunnelLink,
};
#[cfg(test)]
use crate::dreaming_cycle::DreamingSubstrateReader;

/// Snapshot-based production adapter for `DreamingSubstrateReader`.
///
/// `recent_recall_traces`, `existing_tunnels`, `existing_tunnel_rows` and
/// `dreamed_active_tunnels` are snapshotted from the estate at construction
/// via `EstateDreamingReader::new`. `drain_dreaming_window` is NOT
/// snapshotted — it calls the GLK coordinator's `drain_dreaming_items`
/// lazily when the dreaming cycle calls the trait method.
///
/// The snapshots are pure reads (no queue mutation); `drain_dreaming_window`
/// is stateful (it pops jobs from the queue) so it must be a live call, not a
/// pre-fetch.
///
/// `now_epoch_secs` captures the construction instant (epoch-seconds). The
/// dreaming cycle injects the clock once at reader construction so the drain
/// telemetry is deterministic — no SystemTime reads inside the reader.
pub struct EstateDreamingReader<'a> {
    traces: Vec<CycleRecallTraceItem>,
    tunnels: Vec<TunnelLink>,
    /// The non-tombstoned rows of the same `coordinator.all_tunnels` call
    /// `tunnels` is projected from, with their provenance and operational
    /// bits, for REM-ALPHA's declared suppression.
    tunnel_rows: Vec<Tunnel>,
    /// Dreamed-active tunnels for OMEGA retire evaluation.
    /// Snapshotted at construction via `coordinator.all_active_tunnels`, then
    /// filtered to `is_dreamed() == true`. Pre-fetching keeps `dreamed_active_tunnels()`
    /// a cheap `Vec::clone()` inside the cycle — consistent with how `traces` and
    /// `tunnels` are handled.
    dreamed_active: Vec<DreamingTunnelItem>,
    /// Live coordinator reference for the drain call.
    coordinator: &'a EstateCoordinator,
    /// The estate whose dreaming queue this reader drains.
    handle: EstateHandle,
    /// Injected construction timestamp used for drain telemetry.
    now_epoch_secs: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::Arc;

    use genius_locus_kit::coordinator::EstateCoordinator;
    use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::OwnerCredentials;

    fn make_coordinator_and_handle() -> (EstateCoordinator, EstateHandle) {
        let store: Arc<dyn LocusDrawerStore> =
            Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
        let mut coord = EstateCoordinator::new();
        let handle = coord
            .open(store, OwnerCredentials::new("owner"), 0, 100)
            .expect("open");
        (coord, handle)
    }

    // Fresh estate has no dreaming-queue jobs →
    // drain_dreaming_window returns empty.
    #[test]
    fn t8_rdr1_drain_returns_empty_on_fresh_estate() {
        let (coord, handle) = make_coordinator_and_handle();
        let reader = EstateDreamingReader::new(&coord, &handle, "2000-01-01T00:00:00.000Z", "2099-01-01T00:00:00.000Z", 1_000_000.0)
            .expect("new");
        let windows = reader.drain_dreaming_window();
        assert!(windows.is_empty(), "fresh estate has no dreaming-queue jobs");
    }

    // Traces snapshot is empty for a fresh estate.
    #[test]
    fn t8_rdr3_traces_empty_on_fresh_estate() {
        let (coord, handle) = make_coordinator_and_handle();
        let reader = EstateDreamingReader::new(&coord, &handle, "2000-01-01T00:00:00.000Z", "2099-01-01T00:00:00.000Z", 1_000_000.0)
            .expect("new");
        let traces = reader.recent_recall_traces();
        assert!(traces.is_empty());
    }

    // Tunnels snapshot is empty for a fresh estate.
    #[test]
    fn t8_rdr4_tunnels_empty_on_fresh_estate() {
        let (coord, handle) = make_coordinator_and_handle();
        let reader = EstateDreamingReader::new(&coord, &handle, "2000-01-01T00:00:00.000Z", "2099-01-01T00:00:00.000Z", 1_000_000.0)
            .expect("new");
        let tunnels = reader.existing_tunnels();
        assert!(tunnels.is_empty());
    }
}
