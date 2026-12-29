//! `refusal_in`.

use super::COREML_FALLBACK_MARKER;

/// The first line of `lines` that marks a refused plan.
pub fn refusal_in(lines: &[String]) -> Option<String> {
    lines.iter().find(|line| line.contains(COREML_FALLBACK_MARKER)).cloned()
}
