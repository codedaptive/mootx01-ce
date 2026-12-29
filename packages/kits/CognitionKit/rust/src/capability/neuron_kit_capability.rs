use serde::{Deserialize, Serialize};

/// A NeuronKit reasoning capability a recipe sequences. Each case names a
/// shipped NeuronKit surface. The `serde` rename fixes each case's wire string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NeuronKitCapability {
    #[serde(rename = "hybridRecall")]
    HybridRecall,
    #[serde(rename = "synthesize")]
    Synthesize,
    #[serde(rename = "deriveBranch")]
    DeriveBranch,
    #[serde(rename = "promoteBranch")]
    PromoteBranch,
    #[serde(rename = "benchmark")]
    Benchmark,
    #[serde(rename = "runTournament")]
    RunTournament,
    /// `mine_association_rules(matrix, active_row_count, thresholds)` —
    /// pairwise association-rule mining over the co-occurrence matrix O.
    /// A recipe builds a `MatrixO` from the recalled drawer set and
    /// delegates all rule-metric computation here.
    #[serde(rename = "associationRuleMining")]
    AssociationRuleMining,
    /// `BoundedConceptMiner::mine(context)` — bounded formal concept
    /// analysis over a materialized `FormalContext`. A recipe builds the
    /// context from the recalled drawer set's field-value attributes and
    /// delegates all closure/dedup/ordering logic here.
    #[serde(rename = "formalConceptAnalysis")]
    FormalConceptAnalysis,

    /// `RandomWalks::walk_with_restart(seed, steps, restart_probability,
    /// rng_seed, adjacency)` — estate-graph exploratory recall in RowId
    /// space, aggregating visits by row. Consumed by `exploratory_recall_recipe/run_exploratory_recall.rs`.
    #[serde(rename = "exploratoryRecall")]
    ExploratoryRecall,
}

impl NeuronKitCapability {
    /// Declaration order. The capability gate walks this order and reports the
    /// first required capability that is unavailable. Currently 9 capabilities.
    pub const ALL: [NeuronKitCapability; 9] = [
        NeuronKitCapability::HybridRecall,
        NeuronKitCapability::Synthesize,
        NeuronKitCapability::DeriveBranch,
        NeuronKitCapability::PromoteBranch,
        NeuronKitCapability::Benchmark,
        NeuronKitCapability::RunTournament,
        NeuronKitCapability::AssociationRuleMining,
        NeuronKitCapability::FormalConceptAnalysis,
        NeuronKitCapability::ExploratoryRecall,
    ];

    /// The stable string identifier. Equal to the serde rename above.
    pub fn raw_value(self) -> &'static str {
        match self {
            NeuronKitCapability::HybridRecall => "hybridRecall",
            NeuronKitCapability::Synthesize => "synthesize",
            NeuronKitCapability::DeriveBranch => "deriveBranch",
            NeuronKitCapability::PromoteBranch => "promoteBranch",
            NeuronKitCapability::Benchmark => "benchmark",
            NeuronKitCapability::RunTournament => "runTournament",
            NeuronKitCapability::AssociationRuleMining => "associationRuleMining",
            NeuronKitCapability::FormalConceptAnalysis => "formalConceptAnalysis",
            NeuronKitCapability::ExploratoryRecall => "exploratoryRecall",
        }
    }
}
