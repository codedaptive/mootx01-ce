// packager/packager_answer_mode.rs — the answer adjective (never/always/auto)
// and its MCP string form.

/// Selects the response shape adjective at the ARIA boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackagerAnswerMode {
    /// No answer block. Dense rows only, with no gate computation or cliff cutoff.
    Never,
    /// Always compose and prepend an answer block (L1-full minimum).
    Always,
    /// Server selects the response level by confidence gate (L0/L1/rowsOnly).
    Auto,
}

impl PackagerAnswerMode {
    /// Parse from the string value sent over MCP (`"never"`, `"always"`, `"auto"`).
    /// Returns `None` on unknown values — callers must fail-closed (invalidParams).
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "never" => Some(Self::Never),
            "always" => Some(Self::Always),
            "auto" => Some(Self::Auto),
            _ => None,
        }
    }
}
