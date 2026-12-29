// codechi:test zit
//! Twin of Swift `EstatePosture+FrozenHTTPRefusalLineTests`.

use super::EstatePosture;

#[test]
fn frozen_http_refusal_line_names_the_host() {
    let rows = [
        (
            "mootx01 serve",
            "mootx01 serve fatal: --frozen / MOOTX01_FROZEN=1 cannot be combined with --http / MOOTX01_HTTP_PORT \u{2014} the resident daemon runs background workers. Serve a frozen estate over stdio.",
        ),
        (
            "aria-mcp",
            "aria-mcp fatal: --frozen / MOOTX01_FROZEN=1 cannot be combined with --http / MOOTX01_HTTP_PORT \u{2014} the resident daemon runs background workers. Serve a frozen estate over stdio.",
        ),
    ];
    for (host, expected) in rows {
        assert_eq!(EstatePosture::frozen_http_refusal_line(host), expected, "{host}");
    }
}
