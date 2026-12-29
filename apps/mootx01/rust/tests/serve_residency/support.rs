//! The default budget and the refusal assertion shared by the parse pieces.

use mootx01_cli::commands::serve::ServeResidency;
use persistence_kit::{ResidencyHint, ResidentIndexBudget};

/// The budget every refused value falls back to (and the unset default).
pub(super) fn default_budget() -> ResidentIndexBudget {
    ResidentIndexBudget::SystemFraction(0.25)
}

/// `raw` is refused: ram-resident with the default 25% budget, and the warning
/// is exactly `expected_warning` (so it also names `raw` verbatim).
pub(super) fn assert_refused(raw: &str, expected_warning: String) {
    let parsed = ServeResidency::parse(raw);
    assert_eq!(parsed.hint, ResidencyHint::RamResident, "refused hint for {raw:?}");
    assert_eq!(parsed.budget, default_budget(), "refused budget for {raw:?}");
    assert_eq!(parsed.warning, Some(expected_warning), "warning for {raw:?}");
}
