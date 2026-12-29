// hmm_feature_extractor.rs
//
// Production DistillationPipeline feature extractor backed by the deterministic
// HMM/Viterbi tagger from lattice-lib.
//
// All rule logic is a pure character-class scan or HMM call (no regex, no
// wall-clock, no randomness):
//
//   ENT (entity):    noun-tagged tokens via lattice_lib::word_class::hmm_tag
//   REL (relation):  verb-tagged tokens via lattice_lib::word_class::hmm_tag
//   NUM (numerical): tokens where every byte is an ASCII decimal digit (0x30–0x39)
//   TMP (temporal):  4-digit year tokens (YYYY) — the UAX #29 tokenizer
//                    splits "YYYY-MM-DD" on hyphens so only the year component
//                    reaches this check; detected by a pure byte-class scan
//
// Tokenisation: lattice_lib::tokenizer::tokenize (UAX #29 word boundaries).
// Noun/verb tagging: lattice_lib::word_class::hmm_tag, which reads the
// HMMTaggerModel.json artifact. Integer Viterbi with no float rounding keeps
// the output deterministic.
// docFrequency is 0.0 on every emitted feature; the pipeline sets the real
// value from the incidence matrix (Stage 2).
//
// Layer discipline: pure function, no I/O, no state, no substrate.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod distillation_stopwords;
mod is_distillation_stopword;
mod hmm_extract;
mod is_year;

use substrate_ml::distillation_pipeline::FeatureExtractor;

use hmm_extract::hmm_extract;

pub use distillation_stopwords::DISTILLATION_STOPWORDS;

#[cfg(test)]
use lattice_lib::stemmer::stem;
#[cfg(test)]
use substrate_ml::typed_decay_weighting::DistillationFeatureType;
#[cfg(test)]
use is_distillation_stopword::is_distillation_stopword;
#[cfg(test)]
use is_year::is_year;

/// Returns a FeatureExtractor function pointer backed by the deterministic
/// HMM/Viterbi tagger. This is the production extractor.
///
/// Use the returned pointer as the `extract_features` argument to
/// `DistillationPipeline::run` or `distill_cluster` to engage the production
/// semantic extraction path.
pub fn hmm_feature_extractor() -> FeatureExtractor {
    hmm_extract
}

// Note: is_iso_date is not implemented. The UAX #29 word-boundary tokenizer
// (unicode-segmentation) splits "2021-03-15" into ["2021", "03", "15"] —
// hyphenated date strings are never presented as single tokens. Year components
// are classified via is_year.

#[cfg(test)]
mod tests {
    use super::*;

    // Verify the "Project Apollo adopted PostgreSQL in 2021" canonical fixture:
    //   ENT -> apollo, postgresql
    //   REL -> adopted
    //   TMP -> 2021
    //   NUM -> 2021 (each feature type runs separately, so the year is
    //            emitted as both NUM and TMP)
    const APOLLO_SENTENCE: &str = "Project Apollo adopted PostgreSQL in 2021";

    #[test]
    fn entity_extraction_apollo() {
        let features = hmm_extract(APOLLO_SENTENCE, DistillationFeatureType::Entity);
        // value is the stem; display is the surface form. Assert on the surface
        // forms (display) — "apollo" and "postgresql" must appear as entities.
        let displays: Vec<&str> = features.iter().map(|f| f.display.as_str()).collect();
        assert!(
            displays.contains(&"apollo"),
            "expected 'apollo' surface in ENT features; got {:?}",
            displays
        );
        assert!(
            displays.contains(&"postgresql"),
            "expected 'postgresql' surface in ENT features; got {:?}",
            displays
        );
        for f in &features {
            assert_eq!(
                f.value,
                stem(&f.display),
                "value must be the stem of display ({})",
                f.display
            );
        }
    }

    // Stopword filtering: function words tagged Noun/Verb by the HMM are dropped
    // from ENT/REL features. "the", "to", "by" are common HMM-noun mis-tags.
    #[test]
    fn stopwords_dropped_from_entities() {
        // Every distillation stopword must be filtered regardless of HMM tag.
        let text = "the database in the system was migrated by the team to the cloud";
        let features = hmm_extract(text, DistillationFeatureType::Entity);
        for f in &features {
            assert!(
                !is_distillation_stopword(&f.display),
                "stopword '{}' must not appear as an ENT feature",
                f.display
            );
        }
    }

    #[test]
    fn stopwords_dropped_from_relations() {
        let text = "the team has to migrate and they will be doing it by friday";
        let features = hmm_extract(text, DistillationFeatureType::Relation);
        for f in &features {
            assert!(
                !is_distillation_stopword(&f.display),
                "stopword '{}' must not appear as a REL feature",
                f.display
            );
        }
    }

    // Stemming groups morphological variants: migration/migrations share a stem,
    // so the value (grouping key) is identical while the display surfaces differ.
    #[test]
    fn morphological_variants_share_stem_value() {
        // Force the same lemma in two surface forms through the noun path.
        // Use a sentence that the HMM tags the target tokens as nouns.
        let a = hmm_extract("the migration finished", DistillationFeatureType::Entity);
        let b = hmm_extract("the migrations finished", DistillationFeatureType::Entity);
        let mig_a = a.iter().find(|f| f.display == "migration");
        let mig_b = b.iter().find(|f| f.display == "migrations");
        if let (Some(fa), Some(fb)) = (mig_a, mig_b) {
            assert_eq!(fa.value, fb.value, "migration/migrations must share one stem");
            assert_ne!(fa.display, fb.display, "surfaces must differ");
            assert_eq!(fa.value, stem("migration"));
        }
        assert_eq!(stem("migration"), stem("migrations"));
    }

    // The list is pinned at 152 unique words as a cheap drift detector: any
    // edit to DISTILLATION_STOPWORDS must update this count deliberately.
    #[test]
    fn stopword_set_count_matches_swift() {
        assert_eq!(DISTILLATION_STOPWORDS.len(), 152);
    }

    // is_year: boundary checks
    #[test]
    fn is_year_valid() {
        assert!(is_year("2021"));
        assert!(is_year("1999"));
        assert!(is_year("0000"));
    }

    #[test]
    fn is_year_invalid() {
        assert!(!is_year("21"));      // too short
        assert!(!is_year("20210"));   // too long
        assert!(!is_year("202A"));    // non-digit
        assert!(!is_year(""));
    }

    // ISO dates are split by the UAX #29 tokenizer — no is_iso_date tests here.
    // The year component (4-digit) is tested via is_year_* tests above.
    // See the note above this test module for the full explanation.

}
