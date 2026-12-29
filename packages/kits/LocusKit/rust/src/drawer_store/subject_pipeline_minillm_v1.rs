/// Pipeline-version tag for subjects produced by the on-device miniLLM
/// rider. No producer in this crate writes it.
/// Trust ladder (highest first):
/// ai-v1 (filing/backfill AI), minillm-v1 (model rider),
/// consolidation-v1 (deterministic vague writer), seed-v1 (structural
/// seeds), import-v1 (batch seed files, schema v1.1). A version
/// differing from a requested producer contract marks the row a
/// REGENERATION candidate (`count_missing_subject`) — the migration
/// lever.
pub const SUBJECT_PIPELINE_MINILLM_V1: &str = "minillm-v1";
