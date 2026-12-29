//! One corpus entry of a migration run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2MigrationEntry {
    pub id: String,
    pub content: String,
    pub tags: Vec<String>,
}
