#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BoundStatement {
    pub(crate) sql: String,
    pub(crate) params: Vec<rusqlite::types::Value>,
}
