// estate_dreaming_reader/estate_dreaming_reader_impl.rs
//
// Inherent impl of `EstateDreamingReader`.

use genius_locus_kit::{EstateCoordinator, EstateHandle, VerbDispatchError};
use crate::dreaming_cycle::{
    DreamingTunnelItem, RecallTraceItem as CycleRecallTraceItem, TunnelLink,
};

use super::EstateDreamingReader;

impl<'a> EstateDreamingReader<'a> {
    /// Construct the adapter by snapshotting recall traces and tunnels from
    /// the addressed estate through the GeniusLocusKit coordinator surface.
    /// One `all_tunnels` call backs both `existing_tunnels` (each row's
    /// endpoints) and `existing_tunnel_rows` (the non-tombstoned rows).
    ///
    /// `since` and `now` are ISO8601 strings bounding the recall-trace
    /// reward window (both inclusive). `now_epoch_secs` is the same instant
    /// in epoch-seconds — used for drain telemetry. Dreaming-queue windows are
    /// NOT snapshotted here — they are drained lazily via `drain_dreaming_window`.
    ///
    /// All reads go through `coordinator.recent_recall_traces`,
    /// `coordinator.all_tunnels` and `coordinator.all_active_tunnels` — B-1
    /// compliant.
    pub fn new(
        coordinator: &'a EstateCoordinator,
        handle: &EstateHandle,
        since: &str,
        now: &str,
        now_epoch_secs: f64,
    ) -> Result<Self, VerbDispatchError> {
        let raw_traces = coordinator.recent_recall_traces(handle, since, now)?;
        let traces = raw_traces
            .into_iter()
            .map(|t| CycleRecallTraceItem {
                target: t.target.clone(),
                used: t.used(),
            })
            .collect();

        let raw_tunnels = coordinator.all_tunnels(handle)?;
        let tunnels = raw_tunnels
            .iter()
            .map(|t| TunnelLink {
                source_drawer_id: t.source_drawer_id.clone(),
                target_drawer_id: t.target_drawer_id.clone(),
            })
            .collect();
        let tunnel_rows = raw_tunnels
            .into_iter()
            .filter(|t| t.tombstoned_at.is_none())
            .collect();

        // Snapshot dreamed-active tunnels for OMEGA retire evaluation.
        // `all_active_tunnels` excludes retired tunnels (bit 13 clear); filtering to
        // `is_dreamed() == true` enforces the §12.8 guard (declared tunnels never retired).
        // `source_drawer_id` and `target_drawer_id` are Options on the substrate type
        // (room-level tunnels have None endpoints); drawer-pair tunnels always have Some.
        // We skip room-level tunnels (None endpoints) — they cannot be dreamed and are
        // never in the retire population.
        let raw_active = coordinator.all_active_tunnels(handle)?;
        let dreamed_active = raw_active
            .into_iter()
            .filter(|t| t.is_dreamed())
            .filter_map(|t| {
                // Only drawer-pair tunnels (both endpoints Some) enter OMEGA.
                // Room-level tunnels (either endpoint None) are skipped.
                match (&t.source_drawer_id, &t.target_drawer_id) {
                    (Some(src), Some(tgt)) => Some(DreamingTunnelItem {
                        id: t.id.clone(),
                        source_drawer_id: src.clone(),
                        target_drawer_id: tgt.clone(),
                    }),
                    _ => None,
                }
            })
            .collect();

        Ok(EstateDreamingReader {
            traces,
            tunnels,
            tunnel_rows,
            dreamed_active,
            coordinator,
            handle: handle.clone(),
            now_epoch_secs,
        })
    }
}
