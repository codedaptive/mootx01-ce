//! `LoopbackConnGate`: the one-phase connection cap, and its default size. Its impl is in `loopback_conn_gate_admission.rs`.

use std::sync::Mutex;

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - Connection concurrency cap
//
// A loopback-only, single-user local control server. 16 concurrent connections
// is generous for any realistic local dashboard or CLI tool, and low enough to
// protect against a caller that opens many blocking connections before the
// auth/control checks run.
//
// The gate is one phase: admission is the cap.
//   1. try_enqueue() — NON-BLOCKING on the accept thread. Increments the
//      active count; returns false immediately when the depth limit is hit.
//      The accept thread then sheds the connection with HTTP 503 + Retry-After
//      and loops back to accept(). The accept thread NEVER blocks on the gate.
//   2. release() — called when the connection handler finishes (including on
//      error/timeout paths). Decrements the active count, so the next
//      connection the accept thread sees is admitted. No worker ever waits on
//      the gate: admission already reserved the slot.
//
// Slot-leak invariant: every successful try_enqueue() MUST be paired with
// exactly one release(). The RAII guard (OnDrop) is bound on the ACCEPT
// THREAD immediately after try_enqueue succeeds, then moved into the worker
// closure. If std::thread::Builder::spawn fails (OS resource limit), the
// closure and guard are dropped by the Err destructor — releasing the slot
// automatically. If spawn succeeds, the guard lives in the worker and
// releases on any exit path (normal completion, panic, read-timeout).
//
// The Swift twin, MootMgrConnGate (Sources/MootManager/HTTPReadAPI.swift), has
// the same one-phase shape: try-enqueue, release and depth.
// ─────────────────────────────────────────────────────────────────────────────

/// Maximum concurrent connections for the moot-mgr loopback control/read-API server.
///
/// 16 is generous for a single-user local management surface (dashboard, CLI).
/// Connections beyond this cap are shed with HTTP 503 + `Retry-After: 1` rather
/// than allowed to accumulate as unbounded blocking threads. Adjust via
/// `MOOT_MGR_HTTP_MAX_CONNECTIONS` env var if needed for unusual deployments.
pub(super) const MAX_LOOPBACK_CONNECTIONS: usize = 16;

/// One-phase gate that bounds the number of simultaneous in-flight connections
/// on the moot-mgr loopback HTTP server. The `Mutex<usize>` count is the whole
/// gate; nothing ever blocks waiting for a slot.
///
/// The accept thread calls `try_enqueue()` (non-blocking) and binds an RAII guard
/// that releases the slot; the guard moves into the worker, which serves at once
/// because admission already reserved its slot. A missed `release()` leaks a slot, and
/// once `max_concurrent` slots have leaked, every new connection is shed with HTTP 503.
pub struct LoopbackConnGate {
    /// Hard limit on simultaneously-served connections.
    pub(super) max_concurrent: usize,
    /// Number of admitted connections whose handler has not yet released them.
    /// Incremented by `try_enqueue`, decremented by `release`.
    pub(super) active: Mutex<usize>,
}
