#[derive(Debug, Clone, PartialEq)]
pub(crate) enum StatementOutcome {
    Rows(Vec<Vec<(String, rusqlite::types::Value)>>),
    Changes(u64),
}
