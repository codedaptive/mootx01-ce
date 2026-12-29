use std::sync::Arc;

use crate::estate_registry::EstateRegistry;

/// Configuration for a server run. Carries the estate registry the
/// dispatcher will route tool calls against.
///
/// Build via `for_estate(RuntimeEstate)` for production or
/// `default_inmemory()` for tests (unconditionally in-memory).
pub struct ServerConfig {
    pub registry: EstateRegistry,
    pub server_name: String,
    pub server_version: String,
    /// Build serial surfaced by `moot_estate_ping`. Computed once at
    /// construction via `crate::build_serial::derive()` so the filesystem
    /// is not touched on every ping call.
    pub build_serial: String,
    /// Plugin/binary version-skew advisory (empty ⇒ none to report). This
    /// reference server has no plugin concept, so it always constructs with
    /// `String::new()`. Injected into the dispatcher via `with_version_skew`
    /// inside `dispatcher_from_config`, the shared construction function called
    /// by the runtime's hand-off, `run_stdio_loop` and `run_http_loop`; surfaces as the optional
    /// `version_skew` field of `moot_estate_ping` / `moot_estate_status`.
    pub version_skew: String,
    /// Upstream-release advisory provider (see
    /// `crate::dispatcher::UpdateAdvisoryProvider`) surfaced as an
    /// `update_available:` line by ping/status. `None` (both constructors'
    /// default) means no provider — the host (mootx01-cli's resident
    /// `serve`) injects one after `for_estate()`; stdio one-shots and the
    /// aria-mcp dev server leave it unset.
    pub update_advisory: Option<crate::dispatcher::UpdateAdvisoryProvider>,
    /// The estates this serve's hosts serve: one status per `EstateHost` the
    /// runtime builds, the default's first. The runtime fills it once the hosts
    /// exist and before the transport starts. `dispatcher_from_config` hands it to
    /// the dispatcher, which reports each estate's duty state in
    /// `/api/admin/estates`. Empty in both constructors (`server_config_impl.rs`),
    /// which run no roster.
    pub estate_hosts: Vec<crate::estate_host::EstateHostStatus>,
    /// The host's community tools (see
    /// `crate::community_handler::CommunityToolHandler`). `None` in both
    /// constructors (`server_config_impl.rs`); a host sets it through
    /// `runtime::run_mounted_with`.
    /// `dispatcher_from_config` hands it to the dispatcher, where only
    /// `Dispatcher::handle_authenticated` reaches it; the stdio and HTTP lanes
    /// call `handle` and never list or dispatch its tools.
    pub community_handler: Option<Arc<dyn crate::community_handler::CommunityToolHandler>>,
}
