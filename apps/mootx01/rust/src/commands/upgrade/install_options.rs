/// The install routine's options for an upgrade: the agents restart unless
/// `--no-restart`, the permission tiers always (the step itself only touches
/// existing entries), no host skipped.
pub(crate) fn install_options(no_restart: bool) -> super::super::install_convergence::Options {
    super::super::install_convergence::Options { restart_agents: !no_restart, migrate_permissions: true, skip_plugin_hosts: Vec::new() }
}
