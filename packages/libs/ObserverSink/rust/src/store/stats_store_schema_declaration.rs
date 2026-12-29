use super::{make_schema::make_schema, StatsStore};

impl StatsStore {
    /// The current stats store layout without upgrade steps.
    pub fn schema() -> persistence_kit::SchemaDeclaration {
        make_schema()
    }
}
