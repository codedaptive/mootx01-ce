// latent_themes/max_latent_theme_labels.rs
//
// The `MAX_LATENT_THEME_LABELS` constant.

/// Upper bound on distinct labels the dense n×n factorization will accept.
/// n=4096 ⇒ a 4096² × 8B ≈ 128 MB matrix worst case; beyond this the O(n²)
/// allocation becomes a local-DoS vector, so an over-cap input degrades to an
/// empty factorization.
pub const MAX_LATENT_THEME_LABELS: usize = 4096;
