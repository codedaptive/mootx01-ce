// parallel_capture_mode.rs: how captures route during a dual-estate parallel run.

/// Controls how captures are routed during a dual-estate parallel run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParallelCaptureMode {
    /// New captures go to the target only. Source is read-only.
    WriteToTarget,
    /// Reads fall through to source; captures go to target.
    ReadFromSource,
    /// New captures go to both estates simultaneously.
    MirrorBoth,
}
