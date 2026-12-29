//! `render_block`, the coaching block entry point, and its modes-available line.

use super::select_template::select_template;
use crate::mode_registry::MootMode;
use crate::mode_session_state::CoachingSnapshot;

/// Render the coaching block for the given snapshot.
///
/// This is the public entry point — tested by the golden-pin fixture in both
/// Swift and Rust. Returns the complete block string including the header line.
pub fn render_block(snapshot: &CoachingSnapshot) -> String {
    let header = format!("[Moot coaching · call {}]", snapshot.total_calls);
    let body = select_template(snapshot);
    let modes_line = modes_available_line(snapshot);
    format!("{}\n{}\n{}", header, body, modes_line)
}

/// Render the "Modes available: …" attribution breakdown.
///
/// Shows top-3 used modes by percentage and marks unused modes (up to 2).
fn modes_available_line(snapshot: &CoachingSnapshot) -> String {
    let total: usize = snapshot.mode_attribution_counts.values().sum();
    if total == 0 {
        return "Modes available: Recall, Filing, Lenses, Vault, Curator (try mode:\"Recall=Auto\" on your next search).".to_string();
    }

    // Sort by attribution count (descending), ties by name ascending, so output is deterministic.
    let mut sorted: Vec<(&String, &usize)> = snapshot.mode_attribution_counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));

    let all_mode_names: Vec<&'static str> = MootMode::all_cases()
        .iter()
        .map(|m| m.raw_value())
        .collect();

    let mut parts: Vec<String> = Vec::new();

    for (name, &count) in sorted.iter().take(3) {
        let pct = (count as f64 / total as f64 * 100.0) as usize;
        parts.push(format!("{} ({}%)", name, pct));
    }

    // Mark modes with zero attribution as unused (up to 2).
    let used_names: std::collections::HashSet<&str> =
        snapshot.mode_attribution_counts.keys().map(|s| s.as_str()).collect();
    for name in all_mode_names.iter().filter(|&&n| !used_names.contains(n)).take(2) {
        parts.push(format!("{} (unused)", name));
    }

    format!("Modes available: {}.", parts.join(", "))
}
