use super::{judge_load_failure, FactJudgeRuntimeBackend};
use crate::fact_judge_package::{FactJudgeLoader, FactJudgePackage};
use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// The judge packages an activation validated, by their descriptor's package
/// id, for the product factory: `backend` builds a backend over a fresh judge
/// from the package's loader, so a judge unloaded when idle loads again on its
/// next score without re-validating its files. Each entry keeps the loader and
/// the package's template digest, because a child judge load
/// (`MootAIChild::load_backend`) takes that digest and the package itself is
/// dropped at registration. Never a loaded judge, so a registered package holds
/// no model memory.
pub struct FactJudgeBackendRegistry {
    judges: Mutex<BTreeMap<String, RegisteredJudge>>,
}

/// What the registry keeps of one judge package: the loader that builds a fresh
/// judge, and the `template_sha256` the package pinned.
#[derive(Clone)]
struct RegisteredJudge {
    loader: FactJudgeLoader,
    template_sha256: String,
}

impl FactJudgeBackendRegistry {
    pub const fn new() -> Self { Self { judges: Mutex::new(BTreeMap::new()) } }

    /// Keeps `package`'s loader and template digest for `package_id` (a later
    /// activation's replaces both) and drops the package, with the judge it
    /// loaded to validate. The digest is read here, before the drop, so
    /// `judge_template_sha256` can answer after the package is gone.
    pub fn register(&self, package: FactJudgePackage, package_id: &str) {
        let judge = RegisteredJudge { loader: package.loader.clone(), template_sha256: package.template_sha256.clone() };
        drop(package);
        self.judges.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(package_id.to_string(), judge);
    }

    pub fn backend(&self, descriptor: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        let loader = self.judges.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(&descriptor.package_id).map(|judge| judge.loader.clone()).ok_or(RuntimeFailure::UnsupportedPackage)?;
        let judge = loader.load().map_err(judge_load_failure)?;
        Ok(Box::new(FactJudgeRuntimeBackend::new(judge)))
    }

    /// The `template_sha256` of the judge registered for `descriptor`'s package
    /// id, or `None` when none is. A child judge load sends this digest with
    /// the descriptor (`MootAIChild::load_backend(descriptor, Some(digest))`).
    /// Swift twin: `FactJudgeBackendRegistry.judgeTemplateSHA256(for:)`.
    pub fn judge_template_sha256(&self, descriptor: &ModelPackageDescriptor) -> Option<String> {
        self.judges.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(&descriptor.package_id).map(|judge| judge.template_sha256.clone())
    }
}

impl Default for FactJudgeBackendRegistry {
    fn default() -> Self { Self::new() }
}
