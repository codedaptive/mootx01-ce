//! `PagePlan`: how a fetched page is consumed.

use super::*;

/// How a fetched page is consumed: which leading rows are complete, and what
/// the next page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PagePlan {
    /// The first `complete_rows` rows of the page belong to items whose rows
    /// are all on the page; score exactly these.
    pub complete_rows: usize,
    /// What to do after scoring them.
    pub end: PageEnd,
}
