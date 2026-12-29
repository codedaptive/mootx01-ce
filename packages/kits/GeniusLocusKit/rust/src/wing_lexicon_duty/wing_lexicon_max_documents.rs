// WING_LEXICON_MAX_DOCUMENTS: the default wing-lexicon document budget.

/// The default wing-lexicon document budget: the largest admitted cohort a
/// wing lexicon is built for, which every coordinator starts with
/// (`wing_lexicon_budget`). The duty runs a wing of 3 to the budget's sources;
/// the census reports a larger wing as `budgetExceeded`, and the import tail
/// skips and reports it the same way.
pub(crate) const WING_LEXICON_MAX_DOCUMENTS: usize = 4_096;
