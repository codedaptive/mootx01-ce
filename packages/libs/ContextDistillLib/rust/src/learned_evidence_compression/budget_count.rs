//! Budget-token counts of blocks, through the scorer's counter when it has one.

use super::attributed_evidence_block::AttributedEvidenceBlock;
use super::token_scorer::TokenScorer;
use super::units::units;

pub(super) fn budget_count_with_identity(blocks:&[AttributedEvidenceBlock],scorer:Option<&dyn TokenScorer>)->(usize,bool) {
    let mut total=0;let mut all_exact=true;
    for block in blocks {
        let exact=scorer.and_then(|s|s.count_budget_tokens(&block.text).ok().flatten());
        all_exact &= exact.is_some();total+=exact.unwrap_or_else(||units(&block.text).len());
    }
    (total,all_exact)
}

pub(super) fn budget_count(blocks:&[AttributedEvidenceBlock],scorer:Option<&dyn TokenScorer>)->usize {
    budget_count_with_identity(blocks,scorer).0
}
