//! `render`: one passage view rendered from its groups.

use super::passage_view_result::PassageViewResult;
use super::version::VERSION;

pub(super) fn render(
    s: &[char],
    groups: &[[usize; 2]],
    order: Vec<usize>,
    budget: usize,
) -> PassageViewResult {
    let mut spans = Vec::new();
    let mut chunks = Vec::new();
    for (slot, index) in order.iter().enumerate() {
        let mut parts = Vec::new();
        if slot == 0 && groups[0][0] > 0 {
            parts.push([0, groups[0][0]]);
        }
        parts.push(groups[*index]);
        let a = groups[slot][1];
        let b = groups.get(slot + 1).map_or(s.len(), |g| g[0]);
        if a < b {
            parts.push([a, b]);
        }
        chunks.push(
            parts
                .iter()
                .flat_map(|[a, b]| s[*a..*b].iter())
                .collect::<String>(),
        );
        spans.extend(parts);
    }
    let mut taken = 0;
    let mut used = 0;
    for chunk in &chunks {
        let size = chunk.len();
        if taken > 0 && size > budget.saturating_sub(used) {
            break;
        }
        used += size;
        taken += 1;
        if used > budget {
            break;
        }
    }
    PassageViewResult {
        version: VERSION.into(),
        text: chunks[..taken].concat(),
        continuation: chunks[taken..].concat(),
        full_text: chunks.concat(),
        complete: taken == chunks.len(),
        budget_honored: used <= budget,
        budget,
        returned_bytes: used,
        spans,
        group_order: order,
    }
}
