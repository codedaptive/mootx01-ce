// latent_themes/latent_themes_type.rs
//
// The `LatentThemes` struct.

use super::ThemeLoading;

/// The latent-theme factorization of a label co-occurrence.
#[derive(Clone, Debug, PartialEq)]
pub struct LatentThemes {
    pub k: usize,
    pub loadings: Vec<ThemeLoading>,
    pub reconstruction_error: f64,  // widened from f32 at the NeuronKit boundary
}
