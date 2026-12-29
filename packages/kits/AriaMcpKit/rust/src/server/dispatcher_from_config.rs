use std::sync::Arc;

use crate::dispatcher::Dispatcher;

use super::ServerConfig;

/// Construct a production [`Dispatcher`] from a [`ServerConfig`].
///
/// This is the ONLY place a production `Dispatcher` is constructed from a
/// `ServerConfig`. The runtime's hand-off (`runtime::dispatcher_hand_off`,
/// which builds the dispatcher `run_mounted_with` serves on either transport)
/// and both config-taking server loops (`run_stdio_loop`, and `run_http_loop`
/// through `spawn_http_server`) call it, so both transports carry identical
/// wiring. Deleting either advisory builder call
/// (`.with_version_skew` or `.with_update_advisory`) here will turn at least
/// one stdio gate AND the HTTP construction gate RED simultaneously.
/// `.with_estate_hosts` carries the host roster and `.with_community_handler`
/// the host's community tools, which only the authenticated lane reaches.
///
/// `monitoring_control` is `None` for stdio (no stats store in that transport)
/// and `Some(...)` for HTTP when a stats store is configured.
pub(crate) fn dispatcher_from_config(
    config: ServerConfig,
    monitoring_control: Option<Arc<dyn crate::monitoring_control::MonitoringControl>>,
) -> Dispatcher {
    // Destructure first so config.registry can be moved into Dispatcher::new
    // without triggering a "partial move" compile error on the remaining fields.
    let ServerConfig {
        registry,
        server_name,
        server_version,
        build_serial,
        version_skew,
        update_advisory,
        estate_hosts,
        community_handler,
    } = config;
    Dispatcher::new(registry, &server_name, &server_version, &build_serial, monitoring_control)
        .with_version_skew(version_skew)
        // Forwarded even when None (stdio configs carry None, HTTP resident hosts
        // inject the real provider). Both transports share the same builder chain.
        .with_update_advisory(update_advisory)
        // The roster is what `/api/admin/estates` reports duty state from. Carried
        // through here so both transports build their dispatcher the same way.
        .with_estate_hosts(estate_hosts)
        .with_community_handler(community_handler)
}
