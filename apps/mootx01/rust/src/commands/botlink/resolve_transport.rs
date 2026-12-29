use crate::core::daemon_client;

use super::{http_transport, stdio_transport, validate_loopback_http, Outcome, Transport};

/// Resolve the transport. Returns Ok(transport) on success, Err(outcome) when
/// the --http guard fires (exit 64 without any request); see the ordering below.
///
/// Ordering (enforced):
/// 1. `--http` (when present) is loopback-validated FIRST, before the probe
///    and before `--db` is consulted. A bad URL exits 64 even when `--db`
///    pins stdio (the guard always wins).
/// 2. `--db` absent + 250 ms probe finds the daemon → HTTP transport using
///    the override URL's port (when given) or the resolved default port.
/// 3. Otherwise → serve subprocess (stdio transport).
pub fn resolve_transport(
    http: Option<&str>,
    db: Option<&str>,
) -> Result<Transport, Outcome> {
    // Step 1: validate --http first, so a bad URL exits 64 regardless of --db.
    let validated_url = if let Some(url_str) = http {
        match validate_loopback_http(url_str) {
            Some(v) => Some(v),
            None => {
                return Err(Outcome::usage_error(&format!(
                    "'--http' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got '{url_str}'"
                )));
            }
        }
    } else {
        None
    };

    // Step 1b: ROOT PATH ONLY. botLink is an MCP JSON-RPC transport and
    // addresses the dispatcher at `/`. The daemon serves control-plane routes on
    // the same loopback listener; `POST /api/control/unlock` grants a sensitivity
    // tier on a fresh timestamp alone, because authenticating the user is the
    // CLI's job. A `--http` override carrying an arbitrary path would aim this
    // transport at that route and bypass the unlock authority entirely.
    //
    // Enforced HERE rather than in `validate_loopback_http`, whose tests pin its
    // path-accepting behaviour and the attribution built on `path_suffix`. This
    // is the validator's only caller, so the invariant is identical: no transport
    // is ever constructed for a path-bearing URL.
    //
    // `daemon_client::post_frame` currently hardcodes `POST /`; this guard keeps
    // a future URL-respecting HTTP client from silently reintroducing the route.
    if let Some(v) = validated_url.as_ref() {
        if !v.path_suffix.is_empty() {
            return Err(Outcome::usage_error(&format!(
                "'--http' must address the JSON-RPC root path (e.g. http://127.0.0.1:4242), got '{}'",
                http.unwrap_or("")
            )));
        }
    }

    // Step 2: --db absent → try HTTP transport.
    if db.is_none() {
        let port = validated_url
            .as_ref()
            .and_then(|v| v.explicit_port)
            .unwrap_or_else(daemon_client::resolved_port);
        // Portless --http override: the guard accepted the URL (security boundary
        // is the host, not the port). For portless URLs we POST to the daemon's
        // resolved port and the endpoint string carries that same port, so
        // attribution reports the hop actually used, never the literal flag value.
        // The resolved daemon port is the only meaningful local target here.
        if daemon_client::alive(port) {
            let endpoint = validated_url
                .map(|v| v.endpoint_with_port(port))
                .unwrap_or_else(|| format!("http://127.0.0.1:{port}"));
            return Ok(http_transport(port, endpoint));
        }
    }

    // Step 3: stdio subprocess (--db pin or daemon not alive).
    Ok(stdio_transport(db.map(str::to_string)))
}
