// dreaming_cycle/dreaming_proposal_sink.rs
//
// The `DreamingProposalSink` trait.

use super::{ProposeFrameOut, DreamTunnelPair, DreamingDiaryEntry};

/// Write seam: emit a proposal (THETA), write REM-ALPHA's dreamed tunnels,
/// record the cycle diary, prune stale recall-trace rows after the reward
/// sweep, retire unreinforced dreamed tunnels (OMEGA), and append the
/// start/end cycle audit markers.
pub trait DreamingProposalSink {
    fn propose(&mut self, frame: ProposeFrameOut);
    fn record_cycle_diary(&mut self, entry: DreamingDiaryEntry);

    /// Delete recall-trace rows whose `recalled_at` is strictly before
    /// `cutoff_iso`. Called after the reward sweep (step 1) so the
    /// recall_trace table stays bounded. `cutoff_iso` is the canonical
    /// millisecond recalledAt form (`YYYY-MM-DDTHH:MM:SS.fffZ`). The trait
    /// method is infallible; implementations that
    /// persist trace rows route the deletion through the store and capture any
    /// error out-of-band, while in-memory test fakes are a no-op.
    fn prune_recall_traces(&mut self, cutoff_iso: &str);

    /// Retire a tunnel by flipping bit 13 of its `operational_bitmap`.
    ///
    /// Called by `run_omega_cycle` for each unreinforced dreamed tunnel. Infallible:
    /// production implementations route through the GLK
    /// seam and capture errors in `write_errors`; in-memory test fakes no-op.
    /// Default: no-op so existing fakes that do not implement OMEGA compile without
    /// changes.
    ///
    /// `changed_by` is the agent tag ("dreaming-daemon") for audit logs.
    /// `now_epoch_secs` is the deterministic cycle timestamp (i64 for SQLite TEXT storage).
    fn retire_tunnel(&mut self, _tunnel_id: &str, _changed_by: &str, _now_epoch_secs: i64) {
        // Default: no-op. Production adapters override; test fakes that do not
        // test OMEGA retirement inherit this and compile without changes.
    }

    /// Write one dreamed tunnel per pair that cleared REM-ALPHA's § 12.5 gate,
    /// or revive the pair's retired dreamed tunnel. Called once per ALPHA cycle
    /// with every cleared pair, in emitted order, and never with an empty list.
    /// Infallible: production adapters capture errors in `write_errors`.
    /// Default: no-op, so fakes that do not test ALPHA writes compile unchanged.
    ///
    /// `changed_by` is the agent tag ("dreaming-daemon"); `now_epoch_secs` is
    /// the cycle's injected timestamp.
    fn write_dreamed_tunnels(&mut self, _pairs: &[DreamTunnelPair], _changed_by: &str, _now_epoch_secs: f64) {}

    /// Dream-cycle lifecycle bracket, start
    /// side. The daemon passes the caller-owned session id unchanged before step 1;
    /// production adapters append a `dreamStart` audit marker. Default no-op
    /// (fake compatibility). Infallible.
    fn dream_cycle_will_start(&mut self, _session_id: &str, _now_epoch_secs: f64) {}

    /// End bracket: same session id as the matching start. An aborted cycle
    /// emits no end marker, honestly recording the abort.
    fn dream_cycle_did_end(&mut self, _session_id: &str, _now_epoch_secs: f64) {}
}
