//! `render`: the source-order skim of one memory body.

use context_distill_lib::complete_content::ReferenceExpansionLimits;

use super::RecallSkim;

/// Source order, no query ranking, no returned continuation or full body.
pub fn render(original: &str, limits: ReferenceExpansionLimits) -> RecallSkim {
    let reduced = genius_locus_kit::hydration_representation::distilled_rendering(original, limits);
    let view = context_distill_lib::passage_views::skim(&reduced, "", 512, false)
        .expect("fixed positive skim budget");
    let savings = cognition_kit::distilled_savings_text(original, &reduced, true, Some(&view.text));
    RecallSkim { text: view.text, complete: view.complete, budget_honored: view.budget_honored, savings }
}
