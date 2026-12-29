// manager.rs — the moot-mgr manager core.
//
// The manager core: store ownership, the global monitoring on/off switch, the
// retention window, and the read/status + HTTP-payload surface. A PURE OBSERVER
// — it never hosts an estate DB (the admin plane in estate_admin.rs does that).
//
// Responsibilities:
//   1. Own the ObserverSink StatsStore (SQLite) at a configurable path; migrate
//      on start.
//   2. Own the global on/off switch — set_monitoring writes the control flag row.
//      THAT is the broadcast: consumers' sinks read the flag.
//   3. Run a retention pass — run_retention(now) computes cutoff = now - window
//      (the app may read the clock here; determinism applies to engines/libs,
//      not the app's own loop) and rolls off old rows.
//   4. Expose a read/status surface grouped BY DROPBOX and BY ESTATE, plus the
//      HTTP read-API payload builders that project the store into the GUI wire
//      shapes (metadata only — content-safety invariant enforced at the boundary).
//
// ── Proxy behaviour ─────────────────────────────────────────────────────────
// The manager proxies an ARIA_MCP resident daemon for two surfaces: the
// admin/hosted-estate list unioned with local entries in /api/estates, and /api/lattice
// address snapshot.
//
// The proxy uses a raw std::net HTTP GET (daemon_client module) with a 3-second
// total per-request timeout so the console degrades gracefully when the daemon is down:
//
//   /api/lattice      — proxied from `{base}/api/lattice` → LatticeSnapshotPayload
//                       with FDC heading labels from the bundled frame. On any
//                       failure (connect/timeout/non-200/parse): {addresses:[],pending:true}.
//   /api/admin/estates — proxied from `{base}/api/admin/estates` → stored in
//                        EstatesPayload.admin. On failure: None (honest degrade).
//                        HttpReadApi unions this with the local EstateAdmin rows:
//                        local order, whole daemon rows on UUID collisions, then
//                        daemon-only rows in daemon order (ASCII case-insensitive).
//
// Daemon address: a per-manager daemon_base is used without fallback. When None,
// each proxy call uses ARIA_MCP_API_BASE, then daemon.port, then 127.0.0.1:4242
// (daemon_client::resolved_addr).
// See `daemon_client` for the raw GET.
//
// Each item lives in its own file under `manager/`; this file holds the `mod` lines and
// re-exports, so every item is reachable as `crate::manager::X`.

mod build_dropbox_summaries_from_aggregates;
mod clone_metric;
mod encode_q16_base64;
mod fdc_facts;
mod lattice_fdc;
mod lattice_fdc_fdc_facts;
mod manager_error;
mod manager_error_display;
mod manager_error_from_storage_error;
mod manager_error_from_observer_sink_error;
mod max_dropbox_ids_per_query;
mod moot_manager;
mod moot_manager_enrich;
mod moot_manager_estates_payload;
mod moot_manager_events_and_config_payloads;
mod moot_manager_graph_payload;
mod moot_manager_lattice_payload;
mod moot_manager_lexicon_payload;
mod moot_manager_lifecycle;
mod moot_manager_monitoring;
mod moot_manager_retention;
mod moot_manager_server_payload;
mod moot_manager_status;
mod project_event;
mod tail_reversed;

// ─────────────────────── Daemon proxy helpers ────────────────────────────────
//
// These are module-level free functions so they can be unit-tested without a
// live MootManager, and to keep the MootManager impl block focused on its
// public surface.
mod daemon_addr;
mod proxy_admin_estates;
mod proxy_lattice_snapshot;
mod proxy_lattice_snapshot_with;

pub(crate) use fdc_facts::FdcFacts;
pub(crate) use lattice_fdc::LatticeFdc;
pub use manager_error::ManagerError;
pub use moot_manager::MootManager;
pub use project_event::project_event;
pub use proxy_admin_estates::proxy_admin_estates;
pub use proxy_lattice_snapshot::proxy_lattice_snapshot;
pub(crate) use proxy_lattice_snapshot_with::proxy_lattice_snapshot_with;

// `topology_default_view` and `set_topology_default_view`.
#[path = "manager_topology_default_view.rs"]
mod topology_default_view;

// `topology_snapshot_counts`.
#[path = "manager_topology_snapshot_counts.rs"]
mod topology_snapshot_counts;

// `topology_level_payload`.
#[path = "manager_topology_level.rs"]
mod topology_level;

#[cfg(test)]
mod tests;
