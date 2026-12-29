// brain/consolidation_cycle/consolidation_subject_pipeline.rs — the
// pipeline-version tag on consolidation-written subjects.

/// Pipeline-version tag for subjects the consolidation daemon writes on
/// vague items. Deliberately NOT `ai-v1`: these subjects are deterministic
/// first-line caps, not AI-authored assertions, and the distinct tag lets a
/// future miniLLM regeneration sweep target exactly this producer via
/// `count_missing_subject(pipeline_version)`.
pub const CONSOLIDATION_SUBJECT_PIPELINE: &str = "consolidation-v1";
