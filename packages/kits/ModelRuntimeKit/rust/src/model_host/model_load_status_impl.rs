use super::{GPU_FIRST_HINT, ModelLoadState, ModelLoadStatus};

impl ModelLoadStatus {
    /// The `--gpu-first` value a waiting model's reason names: the model a
    /// fresh mootai starts GPU-first to run it. `None` in any other state, and
    /// `None` when the reason lacks the hint, has no closing quote, or names an
    /// empty value. A method, not a field, so the JSON of a status is
    /// unchanged. The value runs from the reason's last `GPU_FIRST_HINT` to its
    /// last quote: a refusal reason may itself contain the hint text (the value
    /// is read after its last occurrence), and a model id carrying a quote
    /// round-trips; a model id or load label must not contain the hint text.
    /// Text after the last quote is ignored. The search is by byte; the hint and
    /// the quote are ASCII, so every cut lands on a character boundary.
    pub fn gpu_first_value(&self) -> Option<String> {
        if self.state != ModelLoadState::Waiting { return None; }
        let reason = self.reason.as_deref()?;
        let rest = &reason[reason.rfind(GPU_FIRST_HINT)? + GPU_FIRST_HINT.len()..];
        // `end > 0`: an empty value (`--gpu-first ""`) names no model.
        let end = rest.rfind('"').filter(|end| *end > 0)?;
        Some(rest[..end].to_string())
    }
}
