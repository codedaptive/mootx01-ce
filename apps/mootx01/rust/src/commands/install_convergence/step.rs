/// One step, as a seam records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step { SettingsDefaults, RequiredModels, PluginPackages, PermissionTiers, EstateSteps, AgentsRestart }
