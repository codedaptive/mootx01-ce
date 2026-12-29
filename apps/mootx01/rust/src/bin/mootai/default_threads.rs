//! `default_threads`: the ONNX Runtime thread count when `--threads` is absent.

/// 75% of the cores (at least one): the CPU share MOOT's models may take
/// beside a large local model (MODELRUNTIMEKIT_SPEC § The model worker program).
pub(super) fn default_threads() -> usize {
    std::thread::available_parallelism().map_or(1, |cores| (cores.get() * 3 / 4).max(1))
}
