use super::{converge_plugin_packages, migrate_permission_tiers, restart_services, seed_settings_defaults, ProductionSteps, Steps};

impl Steps for ProductionSteps {
    fn seed_settings(&self) { seed_settings_defaults(&moot_product_identity::storage::configuration_directory()); }
    fn required_models(&self) -> bool {
        super::super::required_models::install_required_models(&moot_product_identity::installed_share::models_dir(&self.binary),
            self.payload_dirs.clone(), &moot_product_identity::storage::configuration_directory(),
            Some(super::super::models::mootai_compile_run(Ok(self.binary.clone()))))
    }
    fn plugin_packages(&self, skipping: &[String]) { converge_plugin_packages(&self.home, skipping); }
    fn permission_tiers(&self) { migrate_permission_tiers(&self.home); }
    fn restart_agents(&self) { restart_services(); }
}
