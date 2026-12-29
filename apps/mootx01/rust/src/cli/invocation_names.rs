//! `PROXY_INVOCATION_NAME` and `BOTLINK_INVOCATION_NAME`: the argv0 basenames
//! that `resolve_argv0_dispatch` routes on; one table of constants.

/// The argv0 basename that triggers implicit `proxy` dispatch.
pub const PROXY_INVOCATION_NAME: &str = "mootx01-proxy";

/// The argv0 basename that triggers `botlink` namespacing dispatch.
/// Capital L is deliberate — matches the symlink the installer places beside
/// the binary (`mootx01-botLink → mootx01`).
pub const BOTLINK_INVOCATION_NAME: &str = "mootx01-botLink";
