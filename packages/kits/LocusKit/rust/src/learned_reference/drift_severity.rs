/// Drift severity — cookbook §2.4 bits 6–11 (scale-gapped). Unrecognised raws fall
/// back to `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriftSeverity {
    None,
    Minor,
    Major,
    Critical,
}
