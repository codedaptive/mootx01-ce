/// Validated scoring values for `moot_memory_search`. Applied when door is absent.
/// Unknown spellings are rejected at decode with -32602.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2SearchScoring { Raw, Rrf, MatrixAware, Discriminative }
