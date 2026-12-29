use super::ExploratoryResult;

/// Output of the `recall_exploratory` recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExploratoryRecallOutput {
    /// Most-visited drawers in descending visit-count order, excluding the
    /// seed. The seed is the start of exploration, not a result.
    pub results: Vec<ExploratoryResult>,
    /// Total unique RowIds visited by the walk (including the seed).
    pub visited_count: usize,
}
