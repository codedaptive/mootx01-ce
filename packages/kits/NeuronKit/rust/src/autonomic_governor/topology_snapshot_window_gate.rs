use super::topology_rows::TopologyRows;
use super::topology_snapshot_outcome::TopologySnapshotOutcome;
use super::topology_window_state::TopologyWindowState;

pub(super) fn topology_snapshot_window_gate(
    now_epoch_secs: f64,
    window_ms: u64,
    previous_fingerprint: Option<String>,
    state: &mut TopologyWindowState,
    current: String,
    reads: impl FnOnce() -> Option<TopologyRows>,
    compute: impl FnOnce(TopologyRows, Option<String>) -> TopologySnapshotOutcome,
) -> Option<String> {
    if state.signature.as_deref() == Some(current.as_str())
        || state.read_secs.is_some_and(|t| (now_epoch_secs - t) * 1000.0 < window_ms as f64)
    {
        return previous_fingerprint;
    }

    let Some(rows) = reads() else {
        return previous_fingerprint;
    };
    let fingerprint = match compute(rows, previous_fingerprint.clone()) {
        TopologySnapshotOutcome::ReadFailed => return previous_fingerprint,
        TopologySnapshotOutcome::WriteFailed => previous_fingerprint,
        TopologySnapshotOutcome::Written(fp) => {
            state.signature = Some(current);
            Some(fp)
        }
    };
    state.read_secs = Some(now_epoch_secs);
    fingerprint
}
