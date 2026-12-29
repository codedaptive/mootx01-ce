// latent_themes/theme_loading.rs
//
// The `ThemeLoading` struct.

/// One label's soft membership across the latent themes.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeLoading {
    pub label: String,
    pub loadings: Vec<f64>,   // widened from f32 at the NeuronKit boundary
    pub dominant_theme: usize,
}
