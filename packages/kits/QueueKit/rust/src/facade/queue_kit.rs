// QueueKit: the public facade over a mounted QueueBackend.

use std::sync::Mutex;

use crate::backend::QueueBackend;

use super::QueueLatencyWindow;

/// Public facade per QUEUEKIT_SPEC § 1 (signatures in QUEUEKIT_INTERFACE § 3).
///
/// Wraps a concrete `QueueBackend` and adds drain telemetry.
///
/// Generic over `B: QueueBackend`: a concrete backend is monomorphized at the
/// call site, and `QueueKit<Box<dyn QueueBackend>>` holds either one behind a
/// single type (see the blanket impl in
/// `backend/queue_backend_for_box_dyn_queue_backend.rs`). For the common case
/// use `QueueKit<FilesystemBackend>`.
pub struct QueueKit<B: QueueBackend> {
    pub(super) backend: B,
    pub(super) latency_window: Mutex<QueueLatencyWindow>,
    /// Estate tag for queue.* telemetry metrics. Set via `set_estate_tag`.
    pub(super) estate_tag: Mutex<String>,
    /// Epoch-seconds of the last Intellectus metric emission for this QueueKit
    /// instance (every stream it drains).
    /// Starts at 0.0, so the first drain tick with Intellectus enabled emits
    /// exactly when the caller-supplied `now_epoch_secs` is at least
    /// `EMISSION_INTERVAL_S` (30.0). Emission also requires Intellectus to be
    /// enabled: `report_drain_stats` returns before sampling or touching this
    /// epoch while it is disabled. Any real epoch clock passes that test; a test
    /// clock below 30 does not emit on its first call. Guards the 30-second
    /// emission throttle.
    pub(super) last_emission_epoch: Mutex<f64>,
}
