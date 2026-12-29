//! [`control_lock`]: the POST /api/control/lock sensitivity-grant control
//! route, one of three (with `control_grants` and `control_unlock`) that are
//! structurally outside the MCP/JSON-RPC surface.

use crate::dispatcher::Dispatcher;

/// POST /api/control/lock — drops all active sensitivity grants immediately.
///
/// Idempotent. Response: `{"ok":true}`
pub(super) fn control_lock(dispatcher: &Dispatcher) -> (u16, Vec<u8>) {
    dispatcher.sensitivity_ledger.lock();
    eprintln!("all sensitivity grants locked");
    (200, br#"{"ok":true}"#.to_vec())
}
