use super::{InstallOutcome, ModelPackageInstaller, ModelsManifest};

impl ModelPackageInstaller {
    pub fn lines_after_defaults(&self, outcomes: &[InstallOutcome], manifest: &ModelsManifest) -> Vec<String> {
        outcomes.iter().map(|outcome| {
            let id = match outcome {
                InstallOutcome::Installed { id, .. } | InstallOutcome::Unchanged { id }
                | InstallOutcome::Skipped { id, .. } | InstallOutcome::Refused { id, .. } => id,
            };
            match manifest.packages.iter().find(|entry| &entry.id == id) {
                Some(entry) => self.line_after(outcome, entry, None),
                None => outcome.line(),
            }
        }).collect()
    }
}
