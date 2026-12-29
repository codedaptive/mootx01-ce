//! `PassageViewResult`: one rendered passage view and its source offsets.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PassageViewResult {
    pub version: String,
    pub text: String,
    pub continuation: String,
    pub full_text: String,
    pub complete: bool,
    pub budget_honored: bool,
    pub budget: usize,
    pub returned_bytes: usize,
    /// Half-open Unicode scalar offsets into the original body, in output order.
    pub spans: Vec<[usize; 2]>,
    pub group_order: Vec<usize>,
}
