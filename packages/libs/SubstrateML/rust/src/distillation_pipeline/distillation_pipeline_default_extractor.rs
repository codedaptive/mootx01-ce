// distillation_pipeline/distillation_pipeline_default_extractor.rs
//
// The capitalization-heuristic test extractor of `DistillationPipeline`
// (mirrors DistillationPipeline+DefaultExtractor.swift).

use crate::distillation_scorer::ExtractedFeature;
use crate::typed_decay_weighting::DistillationFeatureType;

use super::DistillationPipeline;

impl DistillationPipeline {
    /// Capitalization-heuristic feature extractor for testing.
    ///
    /// Extracts ENT features: words starting with an uppercase letter that are
    /// not the first word of the text (to avoid treating sentence-initial words
    /// as named entities). Returns empty for non-entity feature types.
    pub fn default_extractor(text: &str, feature_type: DistillationFeatureType) -> Vec<ExtractedFeature> {
        if feature_type != DistillationFeatureType::Entity {
            return Vec::new();
        }
        let mut results = Vec::new();
        // Split on space ONLY, dropping empty segments (newlines and tabs are not split).
        // Keeping empties would shift word indices, so the i == 0 sentence-initial
        // guard would skip an empty slot and let capitalized first words leak into entities.
        let words: Vec<&str> = text.split(' ').filter(|w| !w.is_empty()).collect();
        for (i, word) in words.iter().enumerate() {
            if i == 0 {
                continue;
            }
            let first_char = match word.chars().next() {
                Some(c) => c,
                None => continue,
            };
            if !first_char.is_uppercase() || word.len() <= 1 {
                continue;
            }
            let trimmed = word.trim_matches(|c: char| c.is_ascii_punctuation());
            if trimmed.is_empty() {
                continue;
            }
            results.push(ExtractedFeature::new(
                DistillationFeatureType::Entity,
                trimmed,
                0.0,
            ));
        }
        results
    }
}
