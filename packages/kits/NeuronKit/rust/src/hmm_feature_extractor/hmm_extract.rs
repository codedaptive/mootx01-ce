// hmm_feature_extractor/hmm_extract.rs
//
// The `hmm_extract` function.

use lattice_lib::stemmer::stem;
use lattice_lib::tokenizer::tokenize;
use lattice_lib::word_class::{WordClass, hmm_tag};
use substrate_ml::typed_decay_weighting::DistillationFeatureType;
use substrate_ml::distillation_scorer::ExtractedFeature;

use super::is_distillation_stopword::is_distillation_stopword;
use super::is_year::is_year;

/// Inner extraction function (named so it can be stored as a function pointer).
///
/// Tokenises `content` via UAX #29 word-boundary segmentation, lowercases each
/// token, then applies feature-type–specific rules:
///
/// - ENT: noun-tagged tokens (HMM says Noun)
/// - REL: verb-tagged tokens (HMM says Verb)
/// - NUM: tokens where every byte is an ASCII decimal digit
/// - TMP: 4-digit year tokens (YYYY); "YYYY-MM-DD" is split by the tokenizer
///        into three tokens so only the year component is classified TMP
pub(super) fn hmm_extract(
    content: &str,
    feature_type: DistillationFeatureType,
) -> Vec<ExtractedFeature> {
    let tokens = tokenize(content);
    if tokens.is_empty() {
        return vec![];
    }

    let mut results = Vec::new();

    match feature_type {
        DistillationFeatureType::Entity => {
            // ENT: tokens classified as Noun by the HMM tagger, minus function
            // words. Function words recur but are scaffolding, and the HMM tagger
            // mis-tags several of them ("the"/"by") as nouns, so drop them first.
            for token in &tokens {
                let lowered = token.to_lowercase();
                if is_distillation_stopword(&lowered) {
                    continue;
                }
                if hmm_tag(&lowered) == WordClass::Noun {
                    // value = Snowball stem (groups migration/migrations into one df + one
                    // fingerprint bit); display = surface form for the factoid prose.
                    results.push(ExtractedFeature::new_with_display(
                        DistillationFeatureType::Entity,
                        stem(&lowered),
                        0.0,
                        lowered,
                    ));
                }
            }
        }

        DistillationFeatureType::Relation => {
            // REL: tokens classified as Verb by the HMM tagger, minus function words.
            for token in &tokens {
                let lowered = token.to_lowercase();
                if is_distillation_stopword(&lowered) {
                    continue;
                }
                if hmm_tag(&lowered) == WordClass::Verb {
                    // value = stem (unifies migrate/migrates); display = surface.
                    results.push(ExtractedFeature::new_with_display(
                        DistillationFeatureType::Relation,
                        stem(&lowered),
                        0.0,
                        lowered,
                    ));
                }
            }
        }

        DistillationFeatureType::Numerical => {
            // NUM: tokens where every byte is an ASCII decimal digit (0x30–0x39).
            // Pure byte-class scan (no regex).
            for token in &tokens {
                if !token.is_empty() && token.bytes().all(|b| b >= b'0' && b <= b'9') {
                    results.push(ExtractedFeature::new(
                        DistillationFeatureType::Numerical,
                        token.clone(),
                        0.0,
                    ));
                }
            }
        }

        DistillationFeatureType::Temporal => {
            // TMP: tokens that are a 4-digit year (YYYY — all ASCII digits, length 4).
            //
            // Note on ISO dates: the UAX #29 word-boundary tokenizer (unicode-segmentation
            // crate) splits on hyphens, so "2021-03-15" becomes ["2021", "03", "15"].
            // The year component "2021" is classified TMP via the 4-digit check;
            // sub-components "03" and "15" (2-digit) are not classified as TMP.
            //
            // Pure byte-class scan — no regex, no date parsing, no wall-clock.
            for token in &tokens {
                if is_year(token) {
                    results.push(ExtractedFeature::new(
                        DistillationFeatureType::Temporal,
                        token.clone(),
                        0.0,
                    ));
                }
            }
        }
    }

    results
}
