// dreaming_cycle/dreaming_substrate_reader.rs
//
// The `DreamingSubstrateReader` trait.

use super::{RecallTraceItem, TunnelLink, DreamingTunnelItem};

/// Read seam: the substrate reads a dreaming cycle performs.
pub trait DreamingSubstrateReader {
    /// Recall-trace rows in the reward window. (The since/now windowing is
    /// the production adapter's concern; the trait yields the in-window set.)
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem>;

    /// Drained dreaming-queue windows for the estate (step 2). Each inner
    /// Vec is the set of drawer IDs from one DreamingItem — a single recall
    /// event that co-recalled ≥ 2 distinct drawers. The daemon enumerates
    /// all distinct pairs within each window and bumps `co_recall_counts`
    /// once per pair per window. The adapter delegates to the GLK coordinator's
    /// `drain_dreaming_items`, which drains the queue and replies Done.
    /// Returns an empty Vec when the dreaming queue has no pending jobs.
    fn drain_dreaming_window(&self) -> Vec<Vec<String>>;

    /// The drawer endpoints of every tunnel row. No cycle stage reads it for
    /// suppression: REM-ALPHA and REM-THETA both read `existing_tunnel_rows`
    /// and `dreamed_active_tunnels`.
    fn existing_tunnels(&self) -> Vec<TunnelLink>;

    /// Every non-tombstoned tunnel row, with its provenance and operational
    /// bits (dreamed, retired, lifecycle): the twin of Swift
    /// `existingTunnels()`. Both stages read it for declared suppression:
    /// REM-ALPHA suppresses every declared drawer-pair tunnel's pair, retired
    /// or not; REM-THETA suppresses only active declared ones (not retired,
    /// lifecycle `Active`).
    /// Default: empty, so fakes that do not test declared suppression compile
    /// unchanged.
    fn existing_tunnel_rows(&self) -> Vec<locus_kit::tunnel::Tunnel> {
        Vec::new()
    }

    /// All non-retired dreamed tunnels — the OMEGA evaluation population.
    ///
    /// Returns tunnels where `is_dreamed() == true` AND `is_retired() == false`.
    /// Declared tunnels (`is_dreamed() == false`) are excluded so OMEGA never
    /// retires them (§12.8 guard). Default: empty Vec — estates that do not
    /// implement OMEGA leave this returning empty and `run_omega_cycle` exits
    /// early without retiring anything (safe no-op).
    fn dreamed_active_tunnels(&self) -> Vec<DreamingTunnelItem> {
        Vec::new()
    }
}
