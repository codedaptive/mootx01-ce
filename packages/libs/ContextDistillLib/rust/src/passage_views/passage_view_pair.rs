//! `PassageViewPair`: the order and skim views built together.

use serde::Serialize;
use super::passage_view_result::PassageViewResult;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PassageViewPair {
    pub plain: PassageViewResult,
    pub ordered: PassageViewResult,
}
