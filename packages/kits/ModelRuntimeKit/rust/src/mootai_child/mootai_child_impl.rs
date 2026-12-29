use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use crate::ModelComputeUnit;
use super::{monotonic_seconds, ChildKey, ChildSetup, Children, HostingPart, MootAIChild, MootAIChildLimits, MootAIDeathReport,
    MootAIFailure, MootAIModelChild, MootAIUptime};

impl MootAIChild {
    pub const MAXIMUM_DEATHS_IN_A_ROW: u32 = 3;
    pub const COOLDOWN_SECONDS: f64 = 300.0;
    #[cfg(unix)]
    pub const CRASH_SIGNALS: [i32; 5] = [libc::SIGABRT, libc::SIGSEGV, libc::SIGBUS, libc::SIGILL, libc::SIGTRAP];

    pub fn new(executable: impl Into<PathBuf>, arguments_prefix: Vec<OsString>, limits: MootAIChildLimits,
               on_child_death: Option<MootAIDeathReport>) -> Result<Self, MootAIFailure> {
        Self::with_clock(executable, arguments_prefix, limits, Arc::new(monotonic_seconds), on_child_death)
    }

    pub fn with_clock(executable: impl Into<PathBuf>, arguments_prefix: Vec<OsString>, limits: MootAIChildLimits,
                      uptime: MootAIUptime, on_child_death: Option<MootAIDeathReport>) -> Result<Self, MootAIFailure> {
        let setup = ChildSetup::new(executable.into(), arguments_prefix, limits, uptime, on_child_death)?;
        Ok(Self { setup: Arc::new(setup), children: Arc::new(Mutex::new(Children::default())) })
    }

    pub fn child_launches(&self) -> u64 { self.every_child().iter().map(MootAIModelChild::child_launches).sum() }

    pub fn requests_in_flight(&self) -> usize {
        self.every_child().iter().map(MootAIModelChild::requests_in_flight).sum()
    }

    pub fn is_running(&self) -> bool { self.every_child().iter().any(MootAIModelChild::is_running) }

    pub(crate) fn model_child(&self, model: &str) -> Option<MootAIModelChild> { self.model_child_on(model, None) }

    pub(crate) fn model_child_on(&self, model: &str, start_unit: Option<ModelComputeUnit>) -> Option<MootAIModelChild> {
        self.children().by_model.get(&ChildKey::new(model, start_unit)).cloned()
    }

    pub(super) fn children(&self) -> MutexGuard<'_, Children> {
        self.children.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn every_child(&self) -> Vec<MootAIModelChild> { self.children().by_model.values().cloned().collect() }

    pub(super) fn child_for(&self, model: &str, start_unit: Option<ModelComputeUnit>, part: Option<HostingPart>)
        -> MootAIModelChild {
        let key = ChildKey::new(model, start_unit);
        let mut children = self.children();
        let child = children.by_model.entry(key.clone())
            .or_insert_with(|| MootAIModelChild::new(model, key.start_unit, Arc::clone(&self.setup))).clone();
        let hosting = part.filter(|part| children.parts.insert(key, *part) != Some(*part))
            .map(|part| part.of(&children.hosting));
        drop(children);
        if let Some(hosting) = hosting { child.host(|current| *current = hosting); }
        child
    }
}
