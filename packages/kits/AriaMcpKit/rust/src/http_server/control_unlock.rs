//! [`control_unlock`]: the POST /api/control/unlock sensitivity-grant control
//! route, one of three (with `control_grants` and `control_lock`) that are
//! structurally outside the MCP/JSON-RPC surface.

use super::ms_to_iso8601_utc::ms_to_iso8601_utc;
use crate::dispatch::wall_now;
use crate::dispatcher::Dispatcher;

/// POST /api/control/unlock — grants the requested sensitivity tier.
///
/// Request body: `{"tier":"restricted"|"secret","proof":{"ts":<unix ms>}}`
/// Response: `{"ok":true,"tier":"…","expiresAt":"…"}`
pub(super) fn control_unlock(body: &[u8], dispatcher: &Dispatcher) -> (u16, Vec<u8>) {
    let root: serde_json::Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(_) => return (400, br#"{"error":"invalid_json"}"#.to_vec()),
    };

    let tier_raw = match root.get("tier").and_then(|v| v.as_str()) {
        Some(s) => s.to_owned(),
        None => {
            return (
                400,
                b"{\"error\":\"invalid_tier: must be restricted or secret\"}\n".to_vec(),
            )
        }
    };

    let proof_ts_ms = match root
        .get("proof")
        .and_then(|p| p.get("ts"))
        .and_then(|v| v.as_i64())
    {
        Some(ts) => ts,
        None => {
            return (
                400,
                b"{\"error\":\"missing_proof: proof.ts unix ms required\"}\n".to_vec(),
            )
        }
    };

    // Freshness check: reject if timestamp is more than 10 s old or 5 s in the future.
    // This is the endpoint's only check. It verifies no credential: any loopback
    // process that sends a fresh timestamp is granted the tier. BUG K-163.
    // The HTTP layer is the boundary where determinism gives way to real
    // time, so this route reads the wall clock rather than taking `now`.
    let now_ms = wall_now();
    let skew_ms = proof_ts_ms - now_ms;
    if skew_ms < -10_000 || skew_ms > 5_000 {
        return (
            403,
            b"{\"error\":\"proof_stale: timestamp outside 10s window\"}\n".to_vec(),
        );
    }

    match tier_raw.as_str() {
        "restricted" => {
            // restricted grants expire at LOCAL midnight, not UTC. The ledger
            // resolves that boundary against the host timezone's rules on the
            // target local day; this route supplies only the instant of grant.
            dispatcher.sensitivity_ledger.grant_restricted(now_ms);
        }
        "secret" => {
            dispatcher.sensitivity_ledger.grant_secret(now_ms);
        }
        _ => {
            return (
                400,
                b"{\"error\":\"invalid_tier: must be restricted or secret\"}\n".to_vec(),
            )
        }
    }

    // Read back the resulting expiry.
    match dispatcher.sensitivity_ledger.grant_state_snapshot(now_ms) {
        Some((_, expires_at_ms)) => {
            let expires_str = ms_to_iso8601_utc(expires_at_ms);
            let body = format!(r#"{{"ok":true,"tier":"{tier_raw}","expiresAt":"{expires_str}"}}"#);
            eprintln!("{tier_raw} grant issued, expires {expires_str}");
            (200, body.into_bytes())
        }
        None => {
            // Should not happen — we just granted.
            eprintln!("grant issued but ledger returned None snapshot immediately after");
            let body = format!(r#"{{"ok":true,"tier":"{tier_raw}","expiresAt":null}}"#);
            (200, body.into_bytes())
        }
    }
}
