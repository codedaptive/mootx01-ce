//! `ModeSessionState::record_call`: counts one tool call and updates the sticky mode.

use crate::mode_registry::ModeDeclaration;

use super::ModeSessionState;

impl ModeSessionState {
    /// Record a completed tool call and return the new total call count.
    ///
    /// Updates sticky declaration (when sticky_enabled), increments counters,
    /// records bigram from previous call, and updates mode attribution.
    pub fn record_call(&self, tool_name: &str, mode: Option<&ModeDeclaration>) -> usize {
        let mut inner = self.inner.lock().expect("ModeSessionState lock poisoned");

        // Update sticky declaration when sticky is enabled, a mode was declared, AND
        // the mode name is recognized. An unrecognized mode declaration is IGNORED
        // ENTIRELY for sticky purposes: it must not clobber an existing
        // valid sticky declaration. The AI is notified via a hint line by the dispatcher,
        // so fail-open is preserved — only sticky state is unaffected.
        if inner.sticky_enabled() {
            if let Some(m) = mode {
                if m.recognized_mode().is_some() {
                    inner.sticky_declaration = Some(m.clone());
                }
            }
        }

        // Increment total and per-tool counters.
        inner.total_call_count += 1;
        *inner.tool_call_counts.entry(tool_name.to_string()).or_insert(0) += 1;

        // Bigram: record toolA→toolB pair from the previous call.
        if let Some(last) = inner.last_tool_name.clone() {
            let bigram = format!("{}→{}", last, tool_name);
            *inner.bigram_counts.entry(bigram).or_insert(0) += 1;
        }
        inner.last_tool_name = Some(tool_name.to_string());

        // Mode attribution: declared mode name beats inferred bundle.
        let attributed_mode = if let Some(m) = mode {
            if m.recognized_mode().is_some() {
                Some(m.mode_name.clone())
            } else {
                crate::mode_registry::MootMode::inferred_bundle(tool_name)
                    .map(|mm| mm.raw_value().to_string())
            }
        } else {
            crate::mode_registry::MootMode::inferred_bundle(tool_name)
                .map(|mm| mm.raw_value().to_string())
        };
        if let Some(m) = attributed_mode {
            *inner.mode_attribution_counts.entry(m).or_insert(0) += 1;
        }

        inner.total_call_count
    }
}
