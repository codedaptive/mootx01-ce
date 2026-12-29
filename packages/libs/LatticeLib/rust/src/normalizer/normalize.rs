// normalizer/normalize.rs — normalize: compatibility fold, then case fold.

use super::fold;

/// Normalize a token: compatibility fold (`fold`) then Unicode-aware case
/// fold (`to_lowercase`).
pub fn normalize(token: &str) -> String {
    fold(token).to_lowercase()
}
