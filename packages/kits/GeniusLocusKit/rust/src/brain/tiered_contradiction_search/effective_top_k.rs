// `effective_top_k`: clamps a requested `top_k` to the engine's bounds.

use super::TIERED_TOP_K_CEILING;

/// Clamp a requested `top_k` to the engine's bounds. Zero yields zero —
/// the verb answers it with a deterministic empty report rather than
/// guessing a default. Negative requests cannot exist here: `usize`.
pub fn effective_top_k(requested: usize) -> usize {
    requested.min(TIERED_TOP_K_CEILING)
}
