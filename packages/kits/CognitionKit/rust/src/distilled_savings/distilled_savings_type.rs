//! The distilled-recall savings type.

use serde::{Deserialize, Serialize};

use super::DistilledSkim;

// MARK: - DistilledSavings

/// Tokens the distilled payload saved against the original bodies of
/// the same returned records.
///
/// Arithmetic is integer-only, so results are exact and do not depend on float rounding.
///
/// ## Field layout
///
///   - `returned_tokens = distilled_tokens - (skim_omitted ?? 0)`
///   - `saved_tokens = original_tokens - distilled_tokens` (signed)
///   - `saved_percent`: half-away-from-zero rounding, integers only
///   - `skim`: absent when skim was not applied
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistilledSavings {
    /// Tokens sent to the caller: `distilled_tokens - skim_omitted`.
    pub returned_tokens: i64,
    /// Sum of `original_token_count` over the emitted rows that carry a
    /// distilled body: the cost of naive full-body hydration.
    pub original_tokens: i64,
    /// `original_tokens - distilled_tokens`. Negative when the distilled
    /// payload was larger than the original bodies.
    pub saved_tokens: i64,
    /// `saved_tokens * 100 / original_tokens`, rounded half-away-from-zero.
    /// Negative when the payload grew. Zero when `original_tokens == 0`.
    pub saved_percent: i64,
    /// Always `true`: token counts use `ContextDistillLib.estimateTokens`.
    pub estimated: bool,
    /// Name of the estimator that produced the token counts.
    pub estimator: String,
    /// Tokens omitted by skim after distillation. `None` when skim was
    /// not applied (current `moot_recall_distilled` behaviour).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skim: Option<DistilledSkim>,
    /// Human-readable summary of the savings.
    pub display: String,
}
