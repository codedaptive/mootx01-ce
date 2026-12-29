use super::arctic_onnx_logits::arctic_onnx_logits;
use super::arctic_onnx_session::arctic_onnx_session;
use model_runtime_kit::{ModelComputeUnit, RuntimeFailure};
use ort::session::Session;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

pub(crate) struct ArcticOnnxSlot {
    directory: PathBuf,
    model: String,
    preferred: ModelComputeUnit,
    output: String,
    width: Option<usize>,
    session: Mutex<Option<Session>>,
}

impl ArcticOnnxSlot {
    pub(crate) fn open(
        directory: &Path,
        kind: &str,
        preferred: ModelComputeUnit,
        output: String,
        width: Option<usize>,
    ) -> Result<Self, RuntimeFailure> {
        let folder = directory.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let slot = Self {
            directory: directory.to_path_buf(),
            model: format!("{kind} {folder}"),
            preferred,
            output,
            width,
            session: Mutex::new(None),
        };
        *slot.lock() = Some(slot.session()?);
        Ok(slot)
    }

    pub(crate) fn unload(&self) {
        *self.lock() = None;
    }

    pub(crate) fn logits(&self, ids: &[u32], pad: u32, length: usize) -> Result<Vec<f32>, RuntimeFailure> {
        let mut guard = self.lock();
        if guard.is_none() {
            *guard = Some(self.session()?);
        }
        let session = guard.as_mut().ok_or(RuntimeFailure::InferenceFailed)?;
        arctic_onnx_logits(session, ids, pad, length, &self.output)
    }

    fn lock(&self) -> MutexGuard<'_, Option<Session>> {
        self.session.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn session(&self) -> Result<Session, RuntimeFailure> {
        arctic_onnx_session(&self.directory, &self.model, self.preferred, &self.output, self.width)
    }
}
