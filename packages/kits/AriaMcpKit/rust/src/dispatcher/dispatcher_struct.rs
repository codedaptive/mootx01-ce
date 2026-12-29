//! The `Dispatcher` struct and its fields; named `dispatcher_struct.rs`, not
//! `dispatcher.rs`, so the folder module does not repeat its own name (clippy
//! `module_inception`). Its impl blocks are the `dispatcher_*.rs` files beside it.
//! Fields private to the `dispatcher` module are `pub(super)` so those sibling
//! impl files reach them, and nothing outside `dispatcher` does.

use std::sync::Arc;
use context_distill_lib::complete_content::ReferenceExpansionLimits;
use crate::community_handler::CommunityToolHandler;
use crate::estate_posture::EstatePosture;
use crate::estate_registry::EstateRegistry;
use crate::mode_session_state::ModeSessionState;
use crate::sensitivity_grant_ledger::SensitivityGrantLedger;
use crate::surfaced_recall_ledger::SurfacedRecallLedger;
use crate::vault_tools::VaultJobLedger;

use super::UpdateAdvisoryProvider;

/// The method router and tool registry. Owns the estate registry and
/// the tool list; dispatches each inbound request to the right handler.
pub struct Dispatcher {
    pub(crate) registry: EstateRegistry,
    pub(super) server_name: String,
    pub(super) server_version: String,
    pub(super) tools: serde_json::Value,
    /// The selected public surface, built from the vault and memory flags. Its
    /// decoder admits v2 calls
    /// before frozen policy and session processing.
    pub(super) surface: crate::surface::SelectedSurface,
    /// Expansion bounds resolved once from settings, unless supplied by the host.
    pub(super) reference_expansion_limits: ReferenceExpansionLimits,
    /// Session-scoped ledger of drawer ids surfaced by `moot_memory_search`.
    /// Consulted by dereference verbs to trigger reward-trace marking.
    pub(crate) ledger: SurfacedRecallLedger,
    /// Process-scoped ledger of completed vault export/import jobs.
    /// `moot_vault_export` / `moot_vault_import` write here on completion;
    /// `moot_vault_job` reads by job ID. Bounded to 100 entries.
    pub(super) vault_ledger: VaultJobLedger,
    /// sensitivity unlock grant ledger. Process-scoped, RAM-only —
    /// constructed fresh exactly once per `Dispatcher` (i.e. once per
    /// `mootx01 serve` process), so a daemon restart drops any live grant
    /// by construction.
    /// `pub(crate)` so the `http_server` control routes can access it; they
    /// are structurally outside the JSON-RPC/MCP surface.
    pub(crate) sensitivity_ledger: SensitivityGrantLedger,
    /// Build serial surfaced by `moot_estate_ping`. Computed once at
    /// server startup via `crate::build_serial::derive()` and stored here
    /// so the filesystem is not touched on every ping call.
    pub(crate) build_serial: String,
    /// Plugin/binary version-skew advisory injected by the serve host.
    /// Empty string (the default, set in `new`) means no advisory to report.
    /// Passed to `surface::execute` → `execute_estate_diagnostics` →
    /// `EstateDiagnosticsContext.version_skew` where the service populates
    /// it into `EstatePingData` and `EstateStatusData` when non-empty.
    /// Injected via `with_version_skew`; hosts that have no plugin concept
    /// (reference stdio server, aria-mcp dev server) leave it at the default.
    pub(crate) version_skew: String,
    /// Upstream-release advisory provider: returns a one-line "a newer
    /// release exists" message, or `None` when there is nothing to say.
    /// Unlike `version_skew` this is a CLOSURE, not a startup-computed
    /// string: the resident daemon is long-lived and releases ship while
    /// it is running, so freshness requires evaluation at call time. The
    /// host owns rate limiting and the network boundary (mootx01-cli's
    /// `UpdateAdvisor` — this kit never touches the network); the kit only
    /// renders the returned line. Evaluated in `moot_estate_ping` /
    /// `moot_estate_status` ONLY. `None` (the default) means
    /// the host wired no provider — stdio one-shots and the aria-mcp dev
    /// server.
    pub(crate) update_advisory: Option<UpdateAdvisoryProvider>,
    /// Injection seam for daemon telemetry monitoring state.
    ///
    /// `None` when no stats store is configured (stdio mode, test harnesses,
    /// provision-less contexts). The concrete type lives in the serve host
    /// (`StatsStoreMonitoringControl` in `monitoring_control.rs`), which wraps
    /// `observer_sink::StatsStore`. The dispatcher never imports observer_sink directly —
    /// the trait keeps the dependency boundary clean.
    pub(crate) monitoring_control: Option<std::sync::Arc<dyn crate::monitoring_control::MonitoringControl>>,
    /// Per-session mode sticky state and coaching counters.
    ///
    /// One instance per `Dispatcher` (= one per `mootx01 serve` process for stdio,
    /// or one per HTTP dispatcher for HTTP). Uses `Mutex` for interior mutability
    /// so `Dispatcher::handle` stays `&self`.
    pub(super) mode_session_state: Arc<ModeSessionState>,
    /// Live or frozen. A frozen dispatcher refuses every tool in
    /// `tool_mutation_inventory`, runs `moot_memory_search` with internal
    /// origin (no recall-trace rows, no dreaming enqueue), and skips the
    /// reward mark in `note_usage`. `new` derives it from `MOOTX01_FROZEN`
    /// in the process environment (the CLI translates `--frozen` into that
    /// variable before the runtime starts); `with_posture` overrides it for
    /// hosts and tests that hold the posture explicitly. One process, one
    /// posture.
    pub(super) posture: EstatePosture,
    /// Whether the Anthropic memory_20250818 adapter (`memory` tool) is
    /// enabled for this serve session. Derived once in `new` from the
    /// `MOOTX01_MEMORY_TOOL` env var — matching the posture pattern so the
    /// process environment is never consulted per-call inside `dispatch_memory`.
    /// Tests set this via `with_memory_tool_enabled` so no env mutation is needed.
    pub(super) memory_tool_enabled: bool,
    /// Pre-decode transform registrations injected before argument decode.
    ///
    /// In production this is populated by `aria_v2_pre_decode_registrations` with the
    /// mode concern's transform hook, which strips the `mode` global modifier before
    /// decode and injects sticky recall `answer` for `moot_memory_search`. Tests may
    /// add their own registrations to exercise the transform phase with a custom hook.
    pub pre_decode_registrations: Vec<crate::v2::call_chain::V2ChainRegistration>,
    /// The estates this serve's hosts serve, one status per `EstateHost`, set by
    /// `with_estate_hosts`. Empty when the transport runs no host roster (stdio).
    /// `/api/admin/estates` reads it for each listed estate's duty state.
    pub(crate) estate_hosts: Vec<crate::estate_host::EstateHostStatus>,
    /// The host's community tools, set by `with_community_handler`. Only the
    /// authenticated lane (`handle_authenticated`) lists or dispatches them;
    /// `None` (the default) leaves that lane with the provider's tools alone.
    pub(super) community_handler: Option<Arc<dyn CommunityToolHandler>>,
    /// The first-party provider's per-session state (cursors and surfaced
    /// recall), one entry per manager session the authenticated lane serves.
    pub(super) first_party_sessions: crate::first_party_provider::Sessions,
    /// Closes when the closer of the signal given to `with_stop_signal`
    /// closes (the serve's, when its open lane stops). `new` gives a signal no
    /// closer holds, so it never closes.
    pub(super) stop_signal: crate::runtime::StopSignal,
    pub(super) foreground_gate: genius_locus_kit::ForegroundGate,
}
