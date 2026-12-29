// codechi:test rit
use super::{frozen_in_memory_or_http_refusal, EstatePosture};

#[test]
fn frozen_in_memory_is_refused_with_the_exact_line() {
    let posture = EstatePosture::resolve(false, Some("1"));
    assert_eq!(
        frozen_in_memory_or_http_refusal(posture, true, None),
        Some("ARIA_MCP fatal: frozen mode requires an existing estate over stdio.")
    );
}


#[test]
fn live_in_memory_is_not_refused() {
    assert_eq!(frozen_in_memory_or_http_refusal(EstatePosture::Live, true, None), None);
}


/// Frozen with a non-empty `MOOTX01_HTTP_PORT` is refused before the catalog
/// opens, with the same line as `--in-memory`: frozen is stdio-only and needs
/// an existing estate (ARIA_MCP_SERVER_SPEC §7).
#[test]
fn frozen_with_http_port_is_refused() {
    assert_eq!(
        frozen_in_memory_or_http_refusal(EstatePosture::Frozen, false, Some("8080")),
        Some("ARIA_MCP fatal: frozen mode requires an existing estate over stdio.")
    );
}

/// An empty `MOOTX01_HTTP_PORT` and an unset one both select stdio, so
/// frozen with neither is not refused.
#[test]
fn frozen_with_empty_http_port_is_not_refused() {
    for port in [Some(""), None] {
        assert_eq!(
            frozen_in_memory_or_http_refusal(EstatePosture::Frozen, false, port),
            None,
            "MOOTX01_HTTP_PORT={port:?}"
        );
    }
}

/// The HTTP port refusal is frozen-only: a live serve with a port is not
/// refused, with or without `--in-memory`.
#[test]
fn live_with_http_port_is_not_refused() {
    assert_eq!(frozen_in_memory_or_http_refusal(EstatePosture::Live, false, Some("8080")), None);
    assert_eq!(frozen_in_memory_or_http_refusal(EstatePosture::Live, true, Some("8080")), None);
}
