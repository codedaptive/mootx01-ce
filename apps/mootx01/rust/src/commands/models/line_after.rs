use std::path::Path;

use model_runtime_kit::ModelComputeUnit;

use super::{compiled_with_gpu_rerun, InstallOutcome, ManifestEntry, ModelPackageInstaller};

impl ModelPackageInstaller {
    pub fn line_after(&self, outcome: &InstallOutcome, entry: &ManifestEntry, selector: Option<&Path>) -> String {
        let line = outcome.line();
        let Some(compile) = &self.compile else { return line };
        let in_place = matches!(outcome, InstallOutcome::Installed { .. } | InstallOutcome::Unchanged { .. });
        if !in_place || !matches!(entry.kind.as_str(), "finder" | "judge" | "extractor") { return line; }
        let selector = if entry.kind == "judge" { selector.map(Path::to_path_buf).or_else(|| self.configured_selector()) } else { None };
        let report = compiled_with_gpu_rerun(compile, &self.models_dir().join(&entry.id), selector.as_deref(), &ModelComputeUnit::ALL);
        format!("{line}{}", report.suffix())
    }
}
