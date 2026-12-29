use neuron_kit::AntecedentRank;

/// Precedence recipe output: antecedent ranks and the raw entry count
/// fed to the fold.
#[derive(Debug, Clone, PartialEq)]
pub struct PrecedenceOutput {
    pub antecedents: Vec<AntecedentRank>,
    /// Number of audit entries passed to the fold.
    pub entry_count: usize,
}
