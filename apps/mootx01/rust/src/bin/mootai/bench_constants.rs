//! The bench's timing and stack-mark constants: the stress head start, the
//! sample length, and the frames that mean the Neural Engine or the GPU ran.

/// Seconds the stress process gets to load its model before the bench starts.
pub(super) const STRESS_HEAD_START_SECONDS: u64 = 5;
/// Seconds a stack sample lasts.
pub(super) const SAMPLE_SECONDS: u32 = 2;
/// Seconds the timed items run at least: the sample's length and a margin, so the sample sees them run.
pub(super) const SAMPLED_ITEM_SECONDS: f64 = SAMPLE_SECONDS as f64 + 0.5;
/// Stack frames that mean the Neural Engine ran (Core ML's engine dispatch and its driver).
pub(super) const NEURAL_ENGINE_MARKS: [&str; 5] = ["ANERegionCallOpHandler", "H11ANE", "ANEServices", "AppleNeuralEngine", "_ANEClient"];
/// Stack frames that mean the GPU ran (Metal command buffers and the GPU driver).
pub(super) const GPU_MARKS: [&str; 4] = ["MTLCommandBuffer", "AGXMetal", "IOGPU", "MTLDevice"];
