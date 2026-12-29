//! commands/required_models/required_models_impl.rs — `RequiredModels`' methods: ensure every package or one, stage a
//! verified copy, place it; with the tree copy only staging uses.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::refusal::Refusal;
use super::{asset_url, verify, Outcome, Package, RequiredModels, MAXIMUM_ARCHIVE_BYTES};
use crate::commands::models::{normalize_modes, remove_tree, validate_member_types, KEPT_PREFIX};

/// Copy the tree at `source` to `destination` (which must not exist):
/// directories and regular files only; a symlink is refused.
fn copy_tree(source: &Path, destination: &Path) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(source).map_err(|e| format!("{} could not be read: {e}", source.display()))?;
    if meta.file_type().is_symlink() {
        return Err(format!("{} is a symlink", source.display()));
    }
    if meta.file_type().is_dir() {
        std::fs::create_dir(destination).map_err(|e| format!("{} could not be created: {e}", destination.display()))?;
        for entry in std::fs::read_dir(source).map_err(|e| format!("{} could not be listed: {e}", source.display()))? {
            let entry = entry.map_err(|e| format!("{} could not be listed: {e}", source.display()))?;
            copy_tree(&entry.path(), &destination.join(entry.file_name()))?;
        }
    } else if meta.file_type().is_file() {
        std::fs::copy(source, destination).map_err(|e| format!("{} could not be copied: {e}", source.display()))?;
    }
    Ok(())
}

fn settled_outcome(id: String, result: Result<String, Refusal>) -> Outcome {
    match result {
        Ok(source) => Outcome::Installed { id, source },
        Err(Refusal::Failed { reason, .. }) => Outcome::Refused { id, reason },
        Err(Refusal::ReleaseMissing { tag, asset, repository }) => Outcome::ReleaseMissing { id, tag, asset, repository },
        Err(Refusal::ReleaseUnauthorized { tag, asset, repository }) => Outcome::ReleaseUnauthorized { id, tag, asset, repository },
        Err(Refusal::ReleaseCredentialsRefused { tag, asset, repository }) =>
            Outcome::ReleaseCredentialsRefused { id, tag, asset, repository },
    }
}

impl RequiredModels {
    /// Ensure every package, in list order.
    pub fn ensure_all(&self, packages: &[Package]) -> Vec<Outcome> {
        packages.iter().map(|p| self.ensure(p)).collect()
    }

    /// Ensure one package (the steps in `required_models.rs`'s module comment).
    pub fn ensure(&self, package: &Package) -> Outcome {
        let target = self.models_dir.join(&package.id);
        if verify(package, &target).is_none() {
            return Outcome::Unchanged { id: package.id.clone() };
        }
        if let Err(e) = std::fs::create_dir_all(&self.models_dir) {
            return Outcome::Refused { id: package.id.clone(), reason: format!("the models directory could not be created: {e}") };
        }
        let token = format!("{}-{}", std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
        let staging = self.models_dir.join(format!(".staging-{}-{token}", package.id));
        let tarball = self.models_dir.join(format!(".download-{}-{token}.tar.gz", package.id));
        let replaced = self.models_dir.join(format!("{KEPT_PREFIX}{}-{token}", package.id));
        let result = self.stage(package, &staging, &tarball)
            .and_then(|(root, source)| Self::place(&root, &target, &replaced).map(|()| source));
        let keep_replaced = matches!(&result, Err(Refusal::Failed { keep_replaced: true, .. }));
        let mut leftovers = Vec::new();
        for path in [&staging, &tarball, &replaced] {
            if keep_replaced && path == &replaced { continue; }
            if let Err(error) = remove_tree(path) { leftovers.push(format!("{} could not be removed: {error}", path.display())); }
        }
        match result {
            Err(Refusal::Failed { reason, .. }) => {
                let reason = if leftovers.is_empty() { reason } else { format!("{reason}; {}", leftovers.join("; ")) };
                Outcome::Refused { id: package.id.clone(), reason }
            }
            settled => {
                if !leftovers.is_empty() { eprintln!("mootx01: warning: {}", leftovers.join("; ")); }
                settled_outcome(package.id.clone(), settled)
            }
        }
    }

    /// Stage a verified copy of `package` under `staging`, from a payload when
    /// one verifies, else from its fetched release asset. Returns the staged
    /// package root and the source named in the outcome line.
    fn stage(&self, package: &Package, staging: &Path, tarball: &Path) -> Result<(PathBuf, String), Refusal> {
        let own = std::fs::canonicalize(&self.models_dir).unwrap_or_else(|_| self.models_dir.clone());
        for payload in &self.payload_dirs {
            let canonical = std::fs::canonicalize(payload).unwrap_or_else(|_| payload.clone());
            if canonical == own { continue; }
            let source = payload.join(&package.id);
            if verify(package, &source).is_some() { continue; }
            copy_tree(&source, staging)?;
            if let Some(reason) = verify(package, staging) {
                return Err(format!("the release payload's copy did not verify once copied: {reason}").into());
            }
            return Ok((staging.to_path_buf(), "the release payload".to_string()));
        }
        if let Err(error) = (self.fetch)(&asset_url(package, &self.repo), tarball, MAXIMUM_ARCHIVE_BYTES) {
            self.after_anonymous_failure(package, tarball, error)?;
        }
        let digest = crate::core::release::sha256_hex(tarball).map_err(|e| format!("the release asset is unreadable: {e}"))?;
        if digest != package.sha256 {
            return Err(format!("the release asset's sha256 {digest} differs from the list's {}", package.sha256).into());
        }
        crate::core::release::validate_tarball_members(tarball).map_err(|e| e.to_string())?;
        validate_member_types(tarball)?;
        std::fs::create_dir(staging).map_err(|e| format!("the staging directory could not be created: {e}"))?;
        let out = Command::new("tar").arg("-xzf").arg(tarball).arg("-C").arg(staging).output()
            .map_err(|e| format!("cannot run tar: {e}"))?;
        // The archive's modes are its author's: one with a read-only directory
        // would otherwise defeat the staging directory's removal.
        normalize_modes(staging)?;
        if !out.status.success() { return Err(format!("tar exited with status {}", out.status).into()); }
        // The asset holds the package under a directory named by its id, or
        // flat (as tools/encoder-models/fetch-release.sh accepts both).
        let nested = staging.join(&package.id);
        let root = if std::fs::symlink_metadata(&nested).map(|m| m.is_dir()).unwrap_or(false) { nested } else { staging.to_path_buf() };
        if let Some(reason) = verify(package, &root) {
            return Err(format!("the release asset's package does not verify: {reason}").into());
        }
        Ok((root, package.asset.clone()))
    }

    /// Rename `root` to `target`, moving an earlier copy aside first and back
    /// if the rename fails.
    fn place(root: &Path, target: &Path, replaced: &Path) -> Result<(), Refusal> {
        let had_earlier = std::fs::symlink_metadata(target).is_ok();
        if had_earlier {
            std::fs::rename(target, replaced).map_err(|e| format!("the earlier copy could not be moved aside: {e}"))?;
        }
        if let Err(error) = std::fs::rename(root, target) {
            let reason = format!("the package could not be placed: {error}");
            if had_earlier {
                if let Err(error) = std::fs::rename(replaced, target) {
                    return Err(Refusal::Failed {
                        reason: format!("{reason}; the earlier copy could not be restored and is kept at {}: {error}", replaced.display()),
                        keep_replaced: true,
                    });
                }
            }
            return Err(reason.into());
        }
        Ok(())
    }
}
