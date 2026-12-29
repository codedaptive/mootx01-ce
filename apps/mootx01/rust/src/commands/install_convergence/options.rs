/// What a caller asks of the routine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    /// Run the agents restart (step 6).
    pub restart_agents: bool,
    /// Run the permission tiers step (4); false for `install --no-permissions`.
    pub migrate_permissions: bool,
    /// Host ids step 3 leaves alone: the ones an install's own depth pass just applied.
    pub skip_plugin_hosts: Vec<String>,
}
