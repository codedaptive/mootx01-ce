#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArchivedRelation {
    pub source_schema: String,
    pub source_name: String,
    pub archived_name: String,
}
