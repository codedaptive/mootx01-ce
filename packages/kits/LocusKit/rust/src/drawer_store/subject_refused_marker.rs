/// The `subject_pipeline_version` value a producer's refusal leaves on a
/// drawer whose subject stays NULL: `<pipeline>:refused`. The producer's
/// own debt predicate excludes it; every other producer still sees the row
/// as debt.
pub fn subject_refused_marker(pipeline_version: &str) -> String {
    format!("{pipeline_version}:refused")
}
