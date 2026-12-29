//! `skim`: the skim view of a body.

use super::passage_view_result::PassageViewResult;
use super::build_views::build_views;

pub fn skim(
    body: &str,
    query: &str,
    budget: usize,
    ordered: bool,
) -> Result<PassageViewResult, &'static str> {
    build_views(body, query, budget).map(|pair| if ordered { pair.ordered } else { pair.plain })
}
