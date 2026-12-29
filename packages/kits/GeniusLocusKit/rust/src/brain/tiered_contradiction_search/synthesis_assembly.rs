// `SynthesisAssembly`: the synthesis assembler's three deduplicated sections.

use super::{TierFinding, TierLaneCounts};

/// The synthesis assembly: three ranked+trimmed lane lists in, three
/// deduplicated sections out.
#[derive(Debug, Clone, PartialEq)]
pub struct SynthesisAssembly {
    pub tier1: Vec<TierFinding>,
    pub tier2: Vec<TierFinding>,
    pub tier3: Vec<TierFinding>,
    pub tier1_counts: TierLaneCounts,
    pub tier2_counts: TierLaneCounts,
    pub tier3_counts: TierLaneCounts,
}
