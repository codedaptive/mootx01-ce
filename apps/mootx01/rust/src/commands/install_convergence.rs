//! commands/install_convergence.rs — the install routine: the machine steps a
//! fresh `mootx01 install` leaves done, in one place that both
//! `mootx01 install` and `mootx01 upgrade` call, so an upgraded machine is in
//! the state a fresh install of the same version leaves.
//!
//! Steps, in order:
//!   1. settings defaults: seed `config.json` with the computed defaults
//!      (idempotent; an operator's value is never overwritten);
//!   2. required models: every package of the required-model list placed and
//!      verified in the share slot beside the installed binary
//!      (`required_models`), then the model notices file placed there
//!      (`model_notices`). Before the estate steps, so the span encode
//!      backfill finds the encoder;
//!   3. plugin packages: every host that already has a plugin directory is
//!      rematerialized from THIS binary's embedded bundle, and an enabled
//!      Codex plugin refreshed (never creates an install for a host without one);
//!   4. permission tiers: existing ARIA tool permissions in Claude Code's
//!      settings: `ask` entries moved to the current tier, missing ones added
//!      (only when entries already exist);
//!   5. the estate hook: the caller's estate migration steps (upgrade),
//!      nothing for install. A false verdict stops the routine before the restart;
//!   6. agents restart: the registered services restarted so they run this
//!      binary (upgrade, unless --no-restart or the upgrade's own hold restarts
//!      them after the routine; install registers the services itself, which
//!      starts them).
//!
//! What stays outside: the choices only an install makes (client picker,
//! direct MCP entries, the depth for newly selected clients, the encryption
//! opt-out, an existing database's disposition, service registration with its
//! recorded vault posture). An upgrade has no choices to apply and restarts the
//! services from their existing registration rather than rewriting it.

mod converge_plugin_packages;
mod migrate_permission_tiers;
mod options;
mod production_steps;
mod refresh_installed_codex_plugin;
mod restart_services;
mod run;
mod seed_settings_defaults;
mod step;
mod steps;
mod steps_for_production_steps;

pub use converge_plugin_packages::converge_plugin_packages;
pub use migrate_permission_tiers::migrate_permission_tiers;
pub use options::Options;
pub use production_steps::ProductionSteps;
pub use refresh_installed_codex_plugin::refresh_installed_codex_plugin;
pub use restart_services::restart_services;
pub use run::run;
pub use seed_settings_defaults::seed_settings_defaults;
pub use step::Step;
pub use steps::Steps;

#[cfg(test)]
mod tests;
