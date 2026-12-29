use super::super::*;
use std::cell::RefCell;

/// Records each step the routine invokes, in order.
#[derive(Default)]
pub(super) struct Recorder { pub(super) steps: RefCell<Vec<Step>>, pub(super) skipped: RefCell<Vec<String>> }

impl Steps for Recorder {
    fn seed_settings(&self) { self.steps.borrow_mut().push(Step::SettingsDefaults); }
    fn required_models(&self) -> bool { self.steps.borrow_mut().push(Step::RequiredModels); true }
    fn plugin_packages(&self, skipping: &[String]) {
        *self.skipped.borrow_mut() = skipping.to_vec();
        self.steps.borrow_mut().push(Step::PluginPackages);
    }
    fn permission_tiers(&self) { self.steps.borrow_mut().push(Step::PermissionTiers); }
    fn restart_agents(&self) { self.steps.borrow_mut().push(Step::AgentsRestart); }
}
