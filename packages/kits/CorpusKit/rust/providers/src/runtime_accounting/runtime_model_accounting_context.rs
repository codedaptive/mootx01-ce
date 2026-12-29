//! `RuntimeModelAccountingContext`: reserves a loaded model's estimated bytes
//! through the process owner's callbacks.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

use corpus_kit::encoder::EncoderError;

use super::callbacks::{Register, Release};
use super::{ExternalModelResourceEstimate, RuntimeModelAllocationLease};

static NEXT_ALLOCATION_ID: AtomicU64 = AtomicU64::new(1);

/// Registration callbacks supplied by the process owner. CorpusKitProviders
/// does not own or construct a ModelRuntimeKit manager.
#[derive(Clone)]
pub struct RuntimeModelAccountingContext {
    owner_id: String,
    register: Arc<Register>,
    release: Arc<Release>,
}

impl RuntimeModelAccountingContext {
    pub fn new(
        owner_id: impl Into<String>,
        register: impl Fn(ExternalModelResourceEstimate) -> Result<(), String> + Send + Sync + 'static,
        release: impl Fn(String) + Send + Sync + 'static,
    ) -> Self {
        Self {
            owner_id: owner_id.into(),
            register: Arc::new(register),
            release: Arc::new(release),
        }
    }

    pub(crate) fn reserve(
        &self,
        model_id: &str,
        model_directory: &Path,
    ) -> Result<RuntimeModelAllocationLease, EncoderError> {
        if self.owner_id.is_empty() {
            return Err(EncoderError::LoadFailed(
                "runtime accounting owner ID is empty".into(),
            ));
        }
        let installed = installed_bytes(model_directory)?;
        // Match the process runtime's existing native-model admission bound:
        // 3x installed bytes plus 512 MiB of runtime/workspace headroom.
        // This is an estimate, never reported as measured process memory.
        let estimated_peak_bytes = installed.saturating_mul(3).saturating_add(536_870_912);
        let sequence = NEXT_ALLOCATION_ID.fetch_add(1, Ordering::Relaxed);
        let estimate = ExternalModelResourceEstimate {
            id: format!("corpus-model-{model_id}-{}-{sequence}", std::process::id()),
            owner_id: self.owner_id.clone(),
            estimated_peak_bytes,
        };
        (self.register)(estimate.clone()).map_err(|error| {
            EncoderError::LoadFailed(format!(
                "runtime resource admission failed for {model_id}: {error}"
            ))
        })?;
        Ok(RuntimeModelAllocationLease {
            id: estimate.id,
            release: Arc::clone(&self.release),
        })
    }
}

fn installed_bytes(root: &Path) -> Result<i64, EncoderError> {
    if !root.is_dir() {
        return Err(EncoderError::ModelUnavailable(format!(
            "{}: model directory unavailable for runtime accounting",
            root.display()
        )));
    }
    let mut paths = vec![PathBuf::from(root)];
    let mut total = 0i64;
    while let Some(path) = paths.pop() {
        let metadata = fs::symlink_metadata(&path).map_err(|error| {
            EncoderError::LoadFailed(format!(
                "{}: cannot inspect model asset for runtime accounting: {error}",
                path.display()
            ))
        })?;
        if metadata.file_type().is_symlink() {
            return Err(EncoderError::ModelUnavailable(format!(
                "{}: symbolic model asset refused",
                path.display()
            )));
        }
        if metadata.is_dir() {
            let entries = fs::read_dir(&path).map_err(|error| {
                EncoderError::LoadFailed(format!(
                    "{}: cannot enumerate model assets for runtime accounting: {error}",
                    path.display()
                ))
            })?;
            for entry in entries {
                paths.push(
                    entry
                        .map_err(|error| {
                            EncoderError::LoadFailed(format!(
                                "cannot enumerate model assets: {error}"
                            ))
                        })?
                        .path(),
                );
            }
        } else if metadata.is_file() {
            let bytes = i64::try_from(metadata.len()).unwrap_or(i64::MAX);
            total = total.checked_add(bytes).ok_or_else(|| {
                EncoderError::LoadFailed("model asset sizes overflow runtime accounting".into())
            })?;
        }
    }
    if total <= 0 {
        return Err(EncoderError::ModelUnavailable(format!(
            "{}: no model bytes found for runtime accounting",
            root.display()
        )));
    }
    Ok(total)
}
