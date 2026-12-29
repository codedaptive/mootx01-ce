use aria_mcp::estate_posture::EstatePosture;

/// Refuse frozen with `--in-memory` or a non-empty `MOOTX01_HTTP_PORT`.
/// `main` prints the returned line and exits before opening any catalog.
pub(crate) fn frozen_in_memory_or_http_refusal(
    posture: EstatePosture,
    in_memory: bool,
    http_port: Option<&str>,
) -> Option<&'static str> {
    if posture.is_frozen() && (in_memory || http_port.is_some_and(|p| !p.is_empty())) {
        Some("ARIA_MCP fatal: frozen mode requires an existing estate over stdio.")
    } else {
        None
    }
}

#[cfg(test)]
#[path = "frozen_in_memory_or_http_refusal/frozen_in_memory_or_http_refusal_tests.rs"]
mod frozen_in_memory_tests;
