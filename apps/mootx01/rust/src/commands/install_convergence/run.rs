use super::{Options, Steps};

/// Run the routine. Returns the estate hook's verdict; a required-model
/// refusal is reported by its step and does not stop the routine (the next
/// install or upgrade retries it), as the other machine steps.
pub fn run(options: &Options, steps: &dyn Steps, estate_steps: impl FnOnce() -> bool) -> bool {
    steps.seed_settings();
    let _ = steps.required_models();
    steps.plugin_packages(&options.skip_plugin_hosts);
    if options.migrate_permissions { steps.permission_tiers(); }
    if !estate_steps() { return false; }
    if options.restart_agents { steps.restart_agents(); }
    true
}
