// RecallFormula: every formula, its wire name, and the defaults a scoring strategy means.

use crate::recall::GLKRecallScoring;

use super::RecallFormula;

impl RecallFormula {
    /// Every formula in declaration order.
    pub const ALL: [RecallFormula; 12] = [
        RecallFormula::Weighted, RecallFormula::Raw, RecallFormula::Discriminative, RecallFormula::Rrf,
        RecallFormula::Lexical, RecallFormula::LogBlend, RecallFormula::RankConsensus, RecallFormula::CrossRerank,
        RecallFormula::LogAgreement, RecallFormula::SoftOr, RecallFormula::SoftAnd, RecallFormula::Evidence,
    ];

    /// The formula's wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            RecallFormula::Weighted => "weighted",
            RecallFormula::Raw => "raw",
            RecallFormula::Discriminative => "discriminative",
            RecallFormula::Rrf => "rrf",
            RecallFormula::Lexical => "lexical",
            RecallFormula::LogBlend => "logBlend",
            RecallFormula::RankConsensus => "rankConsensus",
            RecallFormula::CrossRerank => "crossRerank",
            RecallFormula::LogAgreement => "logAgreement",
            RecallFormula::SoftOr => "softOr",
            RecallFormula::SoftAnd => "softAnd",
            RecallFormula::Evidence => "evidence",
        }
    }

    /// A formula by name, or `None` for an unknown name (a shape degrades,
    /// never fails).
    pub fn parse(name: &str) -> Option<RecallFormula> {
        RecallFormula::ALL.iter().copied().find(|f| f.as_str() == name.trim())
    }

    /// The formula a scoring strategy means when neither the Shape nor the
    /// manifest names one, for the unionBest lane. `Rrf` has no distinct
    /// fusion on unionBest (its lanes are scored, not ranked) and means `Raw`.
    pub fn union_best_default(scoring: GLKRecallScoring) -> RecallFormula {
        match scoring {
            GLKRecallScoring::MatrixAware => RecallFormula::Weighted,
            GLKRecallScoring::Raw | GLKRecallScoring::Rrf => RecallFormula::Raw,
            GLKRecallScoring::Discriminative => RecallFormula::Discriminative,
        }
    }

    /// The formula a scoring strategy means on the hybrid and corpus-only
    /// lanes when neither the Shape nor the manifest names one: `Raw` is the
    /// ordered list merge (each row's final is the score of the first list
    /// that holds it, the presentation is the lane-priority order); every
    /// other strategy is the reciprocal-rank fusion.
    pub fn lane_list_default(scoring: GLKRecallScoring) -> RecallFormula {
        if scoring == GLKRecallScoring::Raw { RecallFormula::Raw } else { RecallFormula::Rrf }
    }
}
