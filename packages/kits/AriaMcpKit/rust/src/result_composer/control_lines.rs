//! `control_lines`: the deviation-only trailing control lines (§11.3).

use super::{degraded_line, ControlSignals};

/// Emit the deviation-only trailing control lines in the absolute fixed
/// order: discrimination → temporal|walk → degradation → tie note → hint.
pub fn control_lines(signals: &ControlSignals) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // 1. Discrimination (deviation-only: only low/medium render).
    if let Some(disc) = &signals.discrimination {
        match disc.as_str() {
            "low" => lines.push("discrimination: low — top results within epsilon.".to_string()),
            "medium" => lines.push("discrimination: medium — partial separation.".to_string()),
            _ => {} // "high" or unknown: no line
        }
    }
    // 2. Tool-specific narration: temporal XOR walk (at most one).
    if let Some(narration) = &signals.temporal_narration {
        lines.push(narration.clone());
    } else if let Some(stage) = &signals.walk_stage {
        let stopped = if signals.walk_stopped_early.unwrap_or(false) { "yes" } else { "no" };
        lines.push(format!("walk: stage={} stoppedEarly={}", stage, stopped));
    }
    // 3. Degradation.
    if !signals.degraded_stages.is_empty() {
        lines.push(degraded_line(&signals.degraded_stages));
    }
    // 4. Non-determinate tie note.
    if signals.tie_note {
        lines.push("note: additional results share this score on a non-deterministic tie; refine the query".to_string());
    }
    // 5. Coaching hint.
    if let Some(hint) = &signals.hint {
        lines.push(format!("hint: {}", hint));
    }
    lines
}
