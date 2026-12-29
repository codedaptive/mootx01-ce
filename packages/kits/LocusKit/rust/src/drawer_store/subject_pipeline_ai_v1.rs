/// Pipeline-version tag for subjects authored by a calling AI at the
/// capture/mutate boundary (as opposed to the miniLLM producer,
/// `minillm-v1`). Stored in `subject_pipeline_version` as provenance and
/// as the regeneration lever (SPEC B-19).
pub const SUBJECT_PIPELINE_AI_V1: &str = "ai-v1";
