//! The encoder thread count baked into the service.

/// The span encoder's thread count baked into the service at install: the
/// machine's available parallelism, written out so the value is set rather
/// than implied (`MOOTX01_ENCODE_THREADS`, CorpusKit
/// `configured_encode_threads`). A reinstall on a different machine
/// rewrites it.
pub fn install_encode_threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}
