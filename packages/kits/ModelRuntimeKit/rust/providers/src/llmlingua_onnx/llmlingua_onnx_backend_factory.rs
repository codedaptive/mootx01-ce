use super::*;

/// The application supplies an absolute library path, or ORT_DYLIB_PATH.
/// Missing runtime installation is an unavailable backend, never a Candle fallback.
/// `intra_threads` is the session's intra-op thread count (0, the default,
/// is 1; a model-hosting process passes its setting through
/// `with_intra_threads`).
#[derive(Clone, Default)]
pub struct LLMLinguaOnnxBackendFactory { pub(super) runtime_library: Option<PathBuf>, pub(super) engine_check: Option<EngineCheck>, pub(super) intra_threads: usize }
