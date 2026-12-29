use super::*;

impl LLMLinguaOnnxBackendFactory {
    /// Factory that loads ONNX Runtime from `path`. The path is stored unchecked here and handed to
    /// `onnx_runtime_lib::initialize` at load time (`load_placed`), where it takes precedence over
    /// `ORT_DYLIB_PATH`; a different library later in the process is an unavailable backend.
    /// Intra-op threads start at 1 and no engine check is set.
    pub fn with_runtime_library(path: impl Into<PathBuf>) -> Self {
        Self { runtime_library: Some(path.into()), engine_check: None, intra_threads: 1 }
    }
    /// This factory with `threads` intra-op threads per session (0 is 1); the
    /// inter-op count stays 1.
    pub fn with_intra_threads(mut self, threads: usize) -> Self {
        self.intra_threads = threads.max(1);
        self
    }
    pub fn with_engine_check(mut self, check: EngineCheck) -> Self {
        self.engine_check = Some(check);
        self
    }
    /// Load ONNX Runtime through the process owner: this factory's path,
    /// else `ORT_DYLIB_PATH`. The same library again is success; another
    /// library, a missing one or a refused one is an unavailable backend,
    /// never a Candle fallback.
    pub(super) fn initialize(&self) -> Result<(), RuntimeFailure> {
        onnx_runtime_lib::initialize(self.runtime_library.as_deref())
            .map(|_| ())
            .map_err(|_| RuntimeFailure::UnavailableBackend)
    }
}
