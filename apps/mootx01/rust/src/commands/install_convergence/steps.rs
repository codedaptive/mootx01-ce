/// The step implementations: production calls the `install_convergence` step
/// functions, a test passes a recorder.
pub trait Steps {
    fn seed_settings(&self);
    /// Returns whether every required package verified or was installed.
    fn required_models(&self) -> bool;
    fn plugin_packages(&self, skipping: &[String]);
    fn permission_tiers(&self);
    fn restart_agents(&self);
}
