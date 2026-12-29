// word_class_table/word_class_table_cache_impl.rs — WordClassTableCache's JSON build and table-first classifiers.

use super::{WordClassTable, WordClassTableCache};
use crate::novel_token_cache::SHARED_NOVEL_CACHE;
use crate::word_class::{hmm_tag, WordClass};
use std::collections::HashSet;

impl WordClassTableCache {
    /// Build from parsed table bytes.
    pub fn from_json(data: &[u8]) -> Option<Self> {
        let table: WordClassTable = serde_json::from_slice(data).ok()?;
        let noun_set: HashSet<String> = table.nouns.into_iter().collect();
        let verb_set: HashSet<String> = table.verbs.into_iter().collect();
        Some(WordClassTableCache { noun_set, verb_set })
    }

    /// Classify a token for the FDC encoder (Step 1 — word-class tagging).
    ///
    /// The verb set is checked before the noun set, so a token listed under both
    /// resolves to `Verb`.
    ///
    /// Novel tokens (not in either set) are classified via the deterministic
    /// HMM/Viterbi tagger (`word_class::hmm_tag`). HMM is the default novel-token
    /// path on all platforms; Apple `NLTagger` is explicit opt-in. The HMM result
    /// (noun/verb/other) is recorded into `SHARED_NOVEL_CACHE`.
    ///
    /// The FDC conformance fixture (`fdc_conformance.json`) includes tokens
    /// outside the bundled table that reach this path. The HMM byte-identity
    /// gate is `tag_conformance.json` / `lattice_conformance_test.rs`.
    pub fn word_class(&self, token: &str) -> WordClass {
        let lowered = token.to_lowercase();
        if lowered.is_empty() {
            return WordClass::Other;
        }
        // Fast path: verb set first.
        if self.verb_set.contains(&lowered) {
            return WordClass::Verb;
        }
        if self.noun_set.contains(&lowered) {
            return WordClass::Noun;
        }
        // Novel token: classify via the deterministic HMM/Viterbi tagger. Record the
        // result into the process-wide novel-token cache, fire-and-forget and outside
        // the lock.
        let tagged = hmm_tag(&lowered);
        if let Some(cache) = SHARED_NOVEL_CACHE.get() {
            cache.record(&lowered, tagged);
        }
        tagged
    }

    /// Classify a token without recording the novel-token result into the pool
    /// cache.
    ///
    /// Identical fast-path to `word_class`: verb-before-noun table lookup,
    /// constant time. For novel tokens (table misses), classifies via the
    /// deterministic HMM tagger (`hmm_tag`) but does NOT call
    /// `SHARED_NOVEL_CACHE.record` — so user-memory content tokens do not
    /// accumulate in the plaintext pool pipeline.
    ///
    /// Used by the FDC anchor-encode path: `build_encoder_bag_no_record` →
    /// `FdcMatcher::encode_anchor_no_record` → `Fdc::encode_anchor_no_record`
    /// → `capture_with_mode` in `intake.rs`.
    pub fn word_class_no_record(&self, token: &str) -> WordClass {
        let lowered = token.to_lowercase();
        if lowered.is_empty() {
            return WordClass::Other;
        }
        // Fast path: table lookup (verb first).
        if self.verb_set.contains(&lowered) {
            return WordClass::Verb;
        }
        if self.noun_set.contains(&lowered) {
            return WordClass::Noun;
        }
        // Novel token: HMM classify, no pool accumulation.
        // The tag result is byte-identical to word_class; only the
        // SHARED_NOVEL_CACHE.record side effect is omitted.
        hmm_tag(&lowered)
    }

    /// Classify a token using an explicit novel-token tagger choice.
    ///
    /// Identical fast-path to `word_class`: verb-before-noun table lookup,
    /// constant time. The `choice` parameter controls only the novel-token
    /// fallback path. On Rust, `NlTagger` is treated as HMM (the crate has no
    /// NaturalLanguage binding on any target, macOS included); see
    /// `word_class::NovelTokenTaggerChoice`.
    ///
    /// The consumer threads the `NovelTokenTaggerChoice` from the estate's
    /// PersistenceKit `EstateConfiguration.novel_token_tagger` (bridged to this
    /// crate's `word_class::NovelTokenTaggerChoice`).
    pub fn word_class_with_tagger(
        &self,
        token: &str,
        choice: crate::word_class::NovelTokenTaggerChoice,
    ) -> WordClass {
        let lowered = token.to_lowercase();
        if lowered.is_empty() {
            return WordClass::Other;
        }
        if self.verb_set.contains(&lowered) {
            return WordClass::Verb;
        }
        if self.noun_set.contains(&lowered) {
            return WordClass::Noun;
        }
        // Novel token: dispatch on choice. On Rust both Hmm and NlTagger reach HMM.
        let tagged = crate::word_class::hmm_tag_with_choice(&lowered, choice);
        if let Some(cache) = SHARED_NOVEL_CACHE.get() {
            cache.record(&lowered, tagged);
        }
        tagged
    }
}
