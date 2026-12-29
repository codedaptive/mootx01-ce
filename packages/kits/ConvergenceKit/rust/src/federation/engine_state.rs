use super::*;

pub(super) struct EngineState {
    pub(super) enabled: bool,
    pub(super) manifest: Option<SyncManifest>,
    pub(super) storage: Option<Arc<dyn Storage>>,
    pub(super) last_push_secs: Option<i64>,
    pub(super) last_pull_secs: Option<i64>,
    pub(super) inbox: Option<Receiver<SignedEnvelope>>,
    /// Explicitly paired peers. Push is gated on this list being non-empty.
    pub(super) paired_peers: Vec<PairedPeer>,
    // Outbound SyncRecords are durably stored in the `_fed_outbox` SQLite side
    // table. Observer workers write entries there; push() reads entries without
    // consuming them, then confirms (deletes) on success or retains on transport
    // failure.
    /// HLC generator used to mint a monotonic timestamp for an observed change
    /// that arrives without one (the InMemory observer emits `hlc: None`), and
    /// to stamp each push's envelope batch (`mint_batch_hlc`). Shared with the
    /// worker threads so records and envelopes draw from one monotonic clock.
    pub(super) hlc_generator: Arc<Mutex<HLCGenerator>>,
    /// Live observer worker threads — one per push-eligible table subscribed
    /// at `enable`. Stopped and joined on `disable` or drop, except self-joins.
    pub(super) observer_workers: Vec<JoinHandle<()>>,
    /// Cancellation flag shared with every observer worker. Set on `disable` or drop
    /// to wake the workers out of their bounded `recv_timeout` wait and end
    /// their loops.
    /// A flag (not relying on sender-drop) is required because a consumer that
    /// still holds an `Arc<dyn Storage>` clone keeps the observer hub — and its
    /// senders — alive, so the receiver would never disconnect on its own.
    pub(super) observer_stop: Arc<AtomicBool>,
}
