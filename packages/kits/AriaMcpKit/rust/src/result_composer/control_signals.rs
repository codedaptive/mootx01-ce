//! `ControlSignals`, the deviation-only capability signals trailing S1 rows.

use super::TemporalCapability;

/// Deviation-only capability signals that trail S1 rows in a fixed absolute
/// order (§11.3): discrimination → temporal|walk → degradation → tie note → hint.
/// Every field is absent (None/false) at the nominal happy path; the composer
/// emits lines only for non-default states.
#[derive(Debug, Clone, Default)]
pub struct ControlSignals {
    /// Discrimination level: "low" or "medium". None = absent (high separation
    /// or single result — no line rendered).
    pub discrimination: Option<String>,

    /// Full temporal narration text for the `temporal:` line.
    /// Includes the `temporal: ` prefix. None = line absent.
    pub temporal_narration: Option<String>,

    /// Structured capabilities data for the `capabilities.temporal` key.
    /// None = absent from structuredContent even when temporal_narration present
    /// (e.g. loose date-seeking variant has no parseable structure).
    pub temporal_capability: Option<TemporalCapability>,

    /// Walk stage name (e.g. "expansion"). None = line absent.
    pub walk_stage: Option<String>,

    /// Walk early-stop flag. Only consulted when walk_stage is Some.
    pub walk_stopped_early: Option<bool>,

    /// Names of the ranking stages that were unavailable or cut short during
    /// recall (`GLKRecallResult.degraded_stages`, e.g. "unionBest.mmrBudget",
    /// "corpus.embed"). Empty = no degradation line. The names are printed on
    /// the line so the reader learns WHICH stage degraded, never just that one did.
    pub degraded_stages: Vec<String>,

    /// True = emit the non-deterministic tie note line.
    pub tie_note: bool,

    /// Coaching hint text (without the `hint: ` prefix). None = line absent.
    pub hint: Option<String>,
}
