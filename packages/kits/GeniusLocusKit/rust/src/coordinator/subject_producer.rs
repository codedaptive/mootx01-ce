//! `SubjectProducer`: A subject producer: turns drawer content into a one-sentence AI-facing
//! subject.

use super::*;

/// A subject producer: turns drawer content into a one-sentence AI-facing
/// subject. No producer ships until a model exists; tests inject stubs. The
/// producer's pipeline version is stored as provenance on every subject it
/// writes and is the regeneration lever.
pub trait SubjectProducer: Send + Sync {
    /// Provenance tier written to `subject_pipeline_version`
    /// (e.g. `locus_kit::drawer_store::SUBJECT_PIPELINE_MINILLM_V1`).
    fn pipeline_version(&self) -> &str;
    /// Produce a subject for `content`. The sweep cuts an answer over
    /// `SUBJECT_LENGTH_CONTRACT` at its last word boundary within the
    /// contract (`subject_cut_to_contract`), then validates it against
    /// `locus_kit::subject_register` before writing; output still
    /// inadmissible is never stored: the drawer is marked refused with
    /// reason `inadmissible: <violations>`, like a `Refused` error. A
    /// `Refused` error marks the drawer and the sweep continues; an
    /// `Unavailable` error stops the sweep and starts the lane's
    /// five-minute wait.
    fn subject_for_content(&self, content: &str) -> Result<String, SubjectProducerError>;

    /// The pipeline tiers this producer is allowed to REGENERATE, in
    /// addition to NULL rows. Trust ladder by construction: a
    /// producer lists only tiers BELOW itself — never ai-v1, never its
    /// own tier. Default: empty (NULL-only).
    fn regenerates_pipelines(&self) -> Vec<String> {
        Vec::new()
    }
}
