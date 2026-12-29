//! `UpdateAdvisoryProvider`: the host's upstream-release advisory closure.

/// Host-injected provider for the upstream-release advisory surfaced as an
/// `update_available:` line by `moot_estate_ping` / `moot_estate_status`.
/// Returns the advisory line (e.g. "v1.0.34 is available (installed 1.0.33)
/// — upgrade with `mootx01 upgrade`") or `None` when there is nothing to
/// say. The host owns rate limiting, timeouts, and the network boundary;
/// the kit only calls it from the two orientation tools and renders the
/// line. `Arc` because the dispatcher is shared across HTTP connection
/// threads.
pub type UpdateAdvisoryProvider = std::sync::Arc<dyn Fn() -> Option<String> + Send + Sync>;
