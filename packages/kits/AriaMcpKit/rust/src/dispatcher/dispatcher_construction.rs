//! `Dispatcher::new` and the settings read it makes for the expansion limits.

#[cfg(test)]
mod reference_expansion_limits_tests;

use std::path::Path;
use std::sync::{Arc, PoisonError};
use context_distill_lib::complete_content::ReferenceExpansionLimits;
use genius_locus_kit::EstateCatalog;
use moot_product_identity::settings;
use crate::estate_posture::EstatePosture;
use crate::estate_registry::EstateRegistry;
use crate::mode_session_state::ModeSessionState;
use crate::sensitivity_grant_ledger::SensitivityGrantLedger;
use crate::surfaced_recall_ledger::SurfacedRecallLedger;
use crate::vault_tools::VaultJobLedger;

use super::{memory_tool_schema, Dispatcher};

/// Reads the user's own settings for each default dispatcher construction.
/// No product constant is used: it would ignore the user's settings. Hosts
/// may override via `Dispatcher::with_reference_expansion_limits`.
/// A test that constructs a dispatcher without setting the configuration-directory
/// override reads the developer's real config, or the scratch directory another
/// test last set. Intent-span rendering does not read these limits, so its output
/// is unchanged; completeFormV6 rendering (including Skim) uses them to bound expansion.
fn reference_expansion_limits_from(config_dir: &Path) -> ReferenceExpansionLimits {
    ReferenceExpansionLimits::from_settings(&settings::load(config_dir))
}

impl Dispatcher {
    /// Construct from an estate registry, server identity, and build serial.
    ///
    /// `build_serial` is produced by `crate::build_serial::derive()` at
    /// server startup and carried unchanged for the lifetime of the server.
    /// It is surfaced by `moot_estate_ping` so drivers can confirm they are
    /// talking to the most recently compiled binary.
    ///
    /// `version_skew` defaults to an empty string (no advisory). Serve hosts
    /// that know the plugin has a different version from the binary inject it
    /// via `with_version_skew` after `new`. It is threaded through
    /// `surface::execute` → `execute_estate_diagnostics` →
    /// `EstateDiagnosticsContext.version_skew` and surfaces as the optional
    /// `version_skew` field of `moot_estate_ping` and `moot_estate_status`
    /// structured data when non-empty.
    pub fn new(
        registry: EstateRegistry, name: &str, version: &str, build_serial: &str,
        monitoring_control: Option<std::sync::Arc<dyn crate::monitoring_control::MonitoringControl>>,
    ) -> Self {
        let surface = crate::surface::SelectedSurface::selected(
            crate::tool_list::vault_enabled(),
            crate::tool_list::memory_enabled(),
        );
        // Resolve once so tools/list and the intercept gate use the same value.
        // Calling memory_enabled() twice (once for tools, once for the field)
        // is harmless in new() because the env is stable, but it opens a window
        // where a two-call sequence could theoretically differ. More importantly,
        // it means with_memory_tool_enabled() overrides the field while the
        // tools list was built from the env call — leaving them inconsistent.
        // Resolving here and using mem_enabled for both closes that gap at the
        // source. with_memory_tool_enabled() then keeps tools in sync when it
        // overrides the field after construction.
        let mem_enabled = crate::tool_list::memory_enabled();
        // Append the memory tool schema to tools/list when the adapter is
        // enabled. `memory` stays out of the v2 typed registry (and thus out
        // of the v2 capability digest), but must appear in tools/list when
        // MOOTX01_MEMORY_TOOL=1, matching Swift's ToolProjection.tools().
        let mut tools = surface.catalog().clone();
        if mem_enabled {
            if let Some(arr) = tools.as_array_mut() {
                arr.push(memory_tool_schema());
            }
        }
        // Create the mode session state as a local Arc first so we can share it
        // between the struct field and the pre-decode registration factory.
        // In Rust struct literals, one field cannot reference another being
        // initialized in the same expression.
        let mode_session_state = Arc::new(ModeSessionState::new());
        let foreground_gate = registry.coord.lock().unwrap_or_else(PoisonError::into_inner).foreground_gate();
        Dispatcher {
            registry,
            server_name: name.to_owned(),
            server_version: version.to_owned(),
            tools,
            surface,
            reference_expansion_limits: reference_expansion_limits_from(&EstateCatalog::configuration_directory()),
            ledger: SurfacedRecallLedger::new(),
            vault_ledger: VaultJobLedger::new(),
            sensitivity_ledger: SensitivityGrantLedger::new(),
            build_serial: build_serial.to_owned(),
            // Wired post-construction via `with_version_skew` — defaults to
            // empty (no advisory). Serve hosts that know of a plugin/binary
            // version mismatch inject it after `new`.
            version_skew: String::new(),
            // Wired post-construction via `with_update_advisory`, so the many
            // existing `Dispatcher::new` call sites (tests included) stay unchanged.
            update_advisory: None,
            monitoring_control,
            // Spec defaults: sticky_enabled = true, coaching_calls_x = 25.
            // Overridden on the first tool call by provisioned_modes_config
            // read from the default estate's `modes_config` setting (apply_preferences).
            mode_session_state: Arc::clone(&mode_session_state),
            posture: EstatePosture::from_process_environment(),
            // Set from the same resolved value used to build tools/list above,
            // so the catalog and the intercept gate start in agreement.
            memory_tool_enabled: mem_enabled,
            // In production, holds the mode concern's pre-decode transform hook
            // (strips the `mode` global modifier, injects sticky recall `answer`
            // for moot_memory_search).  Test code may replace this field entirely
            // to exercise the transform phase with a custom hook.
            pre_decode_registrations: crate::v2::chain_registry::aria_v2_pre_decode_registrations(
                Arc::clone(&mode_session_state),
            ),
            // Wired post-construction via `with_estate_hosts`. Empty means this serve
            // runs no host roster, so every listed estate reports `unhosted`.
            estate_hosts: Vec::new(),
            // Wired post-construction via `with_community_handler`.
            community_handler: None,
            first_party_sessions: crate::first_party_provider::Sessions::new(),
            stop_signal: crate::runtime::StopSignal::open(),
            foreground_gate,
        }
    }
}
