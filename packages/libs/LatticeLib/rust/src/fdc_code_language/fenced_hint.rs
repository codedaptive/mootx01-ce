// fdc_code_language/fenced_hint.rs — fenced_hint, the hint from the first code fence in a text.

use super::{FencedCodeHint, DEFINITIONS, OPERATIONAL_FENCE_ALIASES};

pub(crate) fn fenced_hint(text: &str) -> Option<FencedCodeHint> {
    for line in text.lines() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with("```") && !trimmed.starts_with("~~~") {
            continue;
        }
        let raw = trimmed[3..].to_ascii_lowercase();
        let token = raw.split_whitespace().next().unwrap_or("");
        let normalized = token.trim_matches(|character| ".{}".contains(character));
        if normalized.is_empty() {
            return Some(FencedCodeHint::Unknown);
        }
        if OPERATIONAL_FENCE_ALIASES.contains(&normalized) {
            return Some(FencedCodeHint::Operational);
        }
        if let Some(definition) = DEFINITIONS
            .iter()
            .find(|definition| definition.aliases.contains(&normalized))
        {
            return Some(FencedCodeHint::Language(definition.language));
        }
        return Some(FencedCodeHint::Unknown);
    }
    None
}
