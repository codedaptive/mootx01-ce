//! How the schema step ended, as `schema_step_operations` reports it to a test
//! outside the crate. Built only for tests and the test-support feature.

/// How the schema step ended: the unsupported-schema refusal keeps its
/// version, every other failure keeps its debug text.
#[derive(Debug)]
pub enum SchemaStepOutcome {
    Done,
    UnsupportedSchema { found: i32 },
    Other(String),
}
