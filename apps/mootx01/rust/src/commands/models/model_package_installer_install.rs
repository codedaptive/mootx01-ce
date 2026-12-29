//! commands/models/model_package_installer_install.rs — `ModelPackageInstaller`' install methods: the models
//! directory, one package, the defaults, the placement around staging, the configured
//! selector and the key write.

use std::path::{Path, PathBuf};

use model_runtime_kit::InstalledModelPackage;
use serde_json::Value;

use super::refusal::Refusal;
use super::{remove_tree, InstallOutcome, ManifestEntry, ModelPackageInstaller, ModelsManifest, KEPT_PREFIX, KINDS};

impl ModelPackageInstaller {
    pub fn models_dir(&self) -> PathBuf { moot_product_identity::installed_share::configured_models_dir(&self.settings_dir) }

    /// Install `entry`, or report why not. A package for a runtime this port
    /// does not take is skipped with a reason; a package `validate` refuses is
    /// not installed.
    pub fn install(&self, entry: &ManifestEntry, selector: Option<&Path>) -> InstallOutcome {
        if !self.runtimes.contains(&entry.runtime) {
            return InstallOutcome::Skipped { id: entry.id.clone(),
                reason: format!("the package is for the {} runtime; this port installs {}", entry.runtime, self.runtimes.join(" or ")) };
        }
        match self.place(entry, selector) {
            Ok(outcome) => outcome,
            Err(reason) => InstallOutcome::Refused { id: entry.id.clone(), reason },
        }
    }

    pub fn install_defaults(&self, manifest: &ModelsManifest) -> Vec<InstallOutcome> {
        let mut outcomes = Vec::new();
        for kind in KINDS {
            for entry in manifest.packages.iter().filter(|p| p.is_default && p.kind == kind) {
                outcomes.push(self.install(entry, None));
            }
        }
        outcomes
    }

    fn place(&self, entry: &ManifestEntry, explicit_selector: Option<&Path>) -> Result<InstallOutcome, String> {
        let models = self.models_dir();
        std::fs::create_dir_all(&models).map_err(|e| format!("the models directory could not be created: {e}"))?;
        let target = models.join(&entry.id);
        let configured = self.configured_selector();
        let selector = if entry.kind == "judge" { explicit_selector.map(Path::to_path_buf).or(configured) } else { None };
        if let Ok(Some(existing)) = InstalledModelPackage::read(&target) {
            let mut files: Vec<_> = entry.files.iter().collect();
            files.sort_by(|a, b| a.path.cmp(&b.path));
            if existing.archive_sha256 == entry.sha256
                && existing.weights_id == entry.weights_id
                && existing.files.iter().eq(files)
                && existing.verify(&target).is_ok()
            {
                if entry.kind == "judge" && !selector.as_deref().is_some_and(Path::is_dir) {
                    return Err("a judge package needs the finder package installed first".to_string());
                }
                self.write_keys(&(self.keys)(&entry.kind, &target)?)?;
                return Ok(InstallOutcome::Unchanged { id: entry.id.clone() });
            }
        }
        let token = format!("{}-{}", std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
        let tarball = models.join(format!(".download-{}-{token}.tar.gz", entry.id));
        let staging = models.join(format!(".staging-{}-{token}", entry.id));
        let replaced = models.join(format!("{KEPT_PREFIX}{}-{token}", entry.id));
        let result = self.stage_and_place(entry, selector.as_deref(), &tarball, &staging, &replaced, &target);
        // Every temporary is removed whatever the result, and a removal that
        // fails is reported, never discarded; an earlier package that could not
        // be put back stays where the reason names it.
        let keep_replaced = matches!(&result, Err(Refusal { keep_replaced: true, .. }));
        let mut leftovers = Vec::new();
        for path in [&tarball, &staging, &replaced] {
            if keep_replaced && path == &replaced { continue; }
            if let Err(error) = remove_tree(path) { leftovers.push(format!("{} could not be removed: {error}", path.display())); }
        }
        match (result, leftovers.is_empty()) {
            (Ok(outcome), true) => Ok(outcome),
            (Ok(outcome), false) => {
                eprintln!("mootx01 models install: warning: {}", leftovers.join("; "));
                Ok(outcome)
            }
            (Err(refusal), true) => Err(refusal.reason),
            (Err(refusal), false) => Err(format!("{}; {}", refusal.reason, leftovers.join("; "))),
        }
    }

    pub(super) fn configured_selector(&self) -> Option<PathBuf> {
        let root: Value = serde_json::from_slice(&std::fs::read(self.settings_dir.join("config.json")).ok()?).ok()?;
        let path = PathBuf::from(root.get("fact_extraction")?.get("selector_package")?.as_str()?);
        path.is_absolute().then_some(path)
    }

    /// Write the `fact_extraction` keys whose current value differs, all in
    /// one `settings::write_values` merge, which preserves every other key: an
    /// extractor's two keys are both written or neither is.
    pub(super) fn write_keys(&self, keys: &[(String, String)]) -> Result<(), String> {
        let current = std::fs::read(self.settings_dir.join("config.json")).ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|root| root.get("fact_extraction").cloned());
        let mut changed: Vec<(String, String)> = keys.iter()
            .filter(|(key, value)| current.as_ref().and_then(|f| f.get(key)).and_then(Value::as_str) != Some(value.as_str()))
            .cloned().collect();
        if changed.is_empty() { return Ok(()); }
        changed.sort();
        moot_product_identity::settings::write_values(&self.settings_dir, "fact_extraction", &changed)
    }
}
