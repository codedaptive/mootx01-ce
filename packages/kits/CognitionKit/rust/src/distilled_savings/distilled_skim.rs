//! The skim-stage savings carried on top of distillation.

use serde::{Deserialize, Serialize};

// MARK: - DistilledSkim

/// Context saved by a skim stage applied on top of distillation.
///
/// Set on the parent field only when the caller supplies skim-omitted tokens.
/// `moot_recall_distilled` supplies none, so its output carries no skim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistilledSkim {
    /// Tokens the skim stage omitted after distillation. Always non-negative.
    pub omitted_tokens: i64,
}
