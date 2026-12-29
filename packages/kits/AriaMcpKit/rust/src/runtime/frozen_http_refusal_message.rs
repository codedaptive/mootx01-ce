/// The stderr line `run` prints before exiting with status 1 when
/// `frozen_http_refused` holds. `banner` is the host identity.
pub fn frozen_http_refusal_message(banner: &str) -> String {
    format!(
        "{banner} fatal: MOOTX01_FROZEN=1 cannot be combined with MOOTX01_HTTP_PORT — the resident daemon runs background workers. Serve a frozen estate over stdio."
    )
}
