// RecallFormula: its default parameter table and whether it reads the cross and span columns.

use std::collections::HashMap;

use super::super::RANK_UTILITY_LANE_WEIGHTS;
use super::RecallFormula;

impl RecallFormula {
    /// Every formula's default parameter table.
    pub fn default_parameters(self) -> HashMap<String, f32> {
        let pairs: &[(&str, f32)] = match self {
            RecallFormula::LogBlend => &[("bm25Penalty", 0.55)],
            RecallFormula::RankConsensus => &[("k", 60.0), ("bonusTop5", 0.05), ("bonusTop10", 0.02), ("bonusTop20", 0.01)],
            RecallFormula::Rrf => &[("k", 60.0)],
            RecallFormula::LogAgreement | RecallFormula::Evidence => RANK_UTILITY_LANE_WEIGHTS,
            RecallFormula::SoftOr | RecallFormula::SoftAnd => {
                let mut table: HashMap<String, f32> =
                    RANK_UTILITY_LANE_WEIGHTS.iter().map(|(k, v)| (k.to_string(), *v)).collect();
                table.insert("p".to_string(), 2.0);
                return table;
            }
            _ => &[],
        };
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    /// Whether the formula, under its resolved `parameters`, reads the
    /// `cross` column, so the union-best lane scores it (a pair inference per
    /// head row). The rank-utility formulas read the cross ORDER when the
    /// `w_cross` weight is positive.
    pub fn reads_cross(self, parameters: &HashMap<String, f32>) -> bool {
        match self {
            RecallFormula::CrossRerank | RecallFormula::RankConsensus => true,
            RecallFormula::LogAgreement | RecallFormula::SoftOr | RecallFormula::SoftAnd | RecallFormula::Evidence => {
                parameters.get("w_cross").copied().unwrap_or(0.0) > 0.0
            }
            RecallFormula::Weighted | RecallFormula::Raw | RecallFormula::Discriminative | RecallFormula::Rrf
            | RecallFormula::Lexical | RecallFormula::LogBlend => false,
        }
    }

    /// Whether the formula, under its resolved `parameters`, reads the `span`
    /// column or the span order, so the plan fills the span column for every
    /// pool row. `Weighted` reads it through its budget
    /// slice, `LogBlend` as a similarity term, `Rrf` and `RankConsensus`
    /// through the span lane rank, and the rank-utility formulas when
    /// `w_span` is positive.
    pub fn reads_span(self, parameters: &HashMap<String, f32>) -> bool {
        match self {
            RecallFormula::Weighted | RecallFormula::LogBlend | RecallFormula::Rrf | RecallFormula::RankConsensus => true,
            RecallFormula::LogAgreement | RecallFormula::SoftOr | RecallFormula::SoftAnd | RecallFormula::Evidence => {
                parameters.get("w_span").copied().unwrap_or(0.0) > 0.0
            }
            RecallFormula::Raw | RecallFormula::Discriminative | RecallFormula::Lexical | RecallFormula::CrossRerank => false,
        }
    }
}
