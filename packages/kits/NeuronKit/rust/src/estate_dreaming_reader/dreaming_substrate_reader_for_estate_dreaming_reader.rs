// estate_dreaming_reader/dreaming_substrate_reader_for_estate_dreaming_reader.rs
//
// `DreamingSubstrateReader` for `EstateDreamingReader`.

use locus_kit::tunnel::Tunnel;
use crate::dreaming_cycle::{
    DreamingSubstrateReader, DreamingTunnelItem, RecallTraceItem as CycleRecallTraceItem,
    TunnelLink,
};

use super::EstateDreamingReader;

impl<'a> DreamingSubstrateReader for EstateDreamingReader<'a> {
    fn recent_recall_traces(&self) -> Vec<CycleRecallTraceItem> {
        self.traces.clone()
    }

    /// Drain pending dreaming-queue windows from the estate.
    ///
    /// Each inner Vec is the set of drawer IDs from one DreamingItem — a
    /// single recall event that co-recalled ≥ 2 distinct drawers. Returns an
    /// empty Vec when the queue has no pending jobs.
    ///
    /// Delegates to `coordinator.drain_dreaming_items`, which drains the queue
    /// and replies Done to the consumed jobs — drain-once semantics.
    fn drain_dreaming_window(&self) -> Vec<Vec<String>> {
        self.coordinator
            .drain_dreaming_items(&self.handle, self.now_epoch_secs)
            .unwrap_or_default()
    }

    fn existing_tunnels(&self) -> Vec<TunnelLink> {
        self.tunnels.clone()
    }

    /// The non-tombstoned tunnel rows snapshotted at construction.
    fn existing_tunnel_rows(&self) -> Vec<Tunnel> {
        self.tunnel_rows.clone()
    }

    /// All non-retired dreamed tunnels for OMEGA retire evaluation.
    ///
    /// Returns the snapshot taken at reader construction via
    /// `coordinator.all_active_tunnels` filtered to `is_dreamed() == true`.
    fn dreamed_active_tunnels(&self) -> Vec<DreamingTunnelItem> {
        self.dreamed_active.clone()
    }
}
