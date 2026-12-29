use super::*;

#[derive(Debug, Clone, PartialEq)]
pub struct FactQueryPage {
    pub facts: Vec<FactQueryRecord>, pub next_cursor: Option<String>, pub enumeration_complete: bool,
    pub coverage: FactCoverage, pub snapshot_revision: String,
}
