//! [`control_grants`]: the GET /api/control/grants sensitivity-grant control
//! route, one of three (with `control_unlock` and `control_lock`) that are
//! structurally outside the MCP/JSON-RPC surface.

use super::ms_to_iso8601_utc::ms_to_iso8601_utc;
use crate::dispatch::wall_now;
use crate::dispatcher::Dispatcher;

/// GET /api/control/grants — returns the current sensitivity grant state.
///
/// Response: `{"tier": "restricted"|"secret"|null, "expiresAt": "<ISO8601 UTC>"|null}`
pub(super) fn control_grants(dispatcher: &Dispatcher) -> (u16, Vec<u8>) {
    // The HTTP layer is the boundary where determinism gives way to real
    // time, so this route reads the wall clock rather than taking `now`.
    let now_ms = wall_now();
    match dispatcher.sensitivity_ledger.grant_state_snapshot(now_ms) {
        Some((tier, expires_at_ms)) => {
            let tier_str = match tier {
                crate::sensitivity_grant_ledger::SensitivityTier::Restricted => "restricted",
                crate::sensitivity_grant_ledger::SensitivityTier::Secret => "secret",
            };
            let expires_str = ms_to_iso8601_utc(expires_at_ms);
            let body = format!(r#"{{"tier":"{tier_str}","expiresAt":"{expires_str}"}}"#);
            (200, body.into_bytes())
        }
        None => (200, br#"{"tier":null,"expiresAt":null}"#.to_vec()),
    }
}
