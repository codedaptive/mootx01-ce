// fdc_matcher/fdc_matcher_impl.rs — FdcMatcher's constructors, encode entry points and scoring.
//
// FILE SIZE: over 150 lines because it is one impl block (S-535).

use super::build_idf_by_id::build_idf_by_id;
use super::build_index_by_id::build_index_by_id;
use super::build_norms::build_norms;
use super::build_sig_term_ids::build_sig_term_ids;
use super::build_source_term_ids::build_source_term_ids;
use super::intern_terms::intern_terms;
use super::special_classification::special_classification;
use super::{
    FdcMatcher, InternedBag, OwnedEvidence, ScoreMode, MAX_TIED_WINNERS_FOR_CLASSIFICATION,
    MINIMUM_BRANCH_DOMINANCE_RATIO, MINIMUM_TRUSTED_EVIDENCE_SCORE,
};
use crate::concept_bag::{build_encoder_bag, ConceptBag};
use crate::fdc_frame::FdcFrame;
use crate::fdc_semantic_ranker::FdcSemanticRanker;
use crate::fdc_signatures::FdcSignatures;
use crate::lexicon::CanonicalizationLexicon;
use std::collections::HashMap;
use std::sync::Arc;

impl FdcMatcher {
    pub fn new(
        lexicon: CanonicalizationLexicon,
        frame: FdcFrame,
        signatures: &FdcSignatures,
        stop_threshold: usize,
    ) -> Self {
        Self::new_with_mode(lexicon, frame, signatures, stop_threshold, ScoreMode::Raw)
    }

    pub fn new_with_mode(
        lexicon: CanonicalizationLexicon,
        frame: FdcFrame,
        signatures: &FdcSignatures,
        stop_threshold: usize,
        score_mode: ScoreMode,
    ) -> Self {
        Self::new_with_mode_and_hierarchy(
            lexicon,
            frame,
            signatures,
            stop_threshold,
            score_mode,
            false,
        )
    }

    pub fn new_with_mode_and_hierarchy(
        lexicon: CanonicalizationLexicon,
        frame: FdcFrame,
        signatures: &FdcSignatures,
        stop_threshold: usize,
        score_mode: ScoreMode,
        use_hierarchical_resolution: bool,
    ) -> Self {
        Self::new_with_mode_hierarchy_and_semantic(
            lexicon,
            frame,
            signatures,
            stop_threshold,
            score_mode,
            use_hierarchical_resolution,
            None,
        )
    }

    pub fn new_with_mode_hierarchy_and_semantic(
        lexicon: CanonicalizationLexicon,
        frame: FdcFrame,
        signatures: &FdcSignatures,
        stop_threshold: usize,
        score_mode: ScoreMode,
        use_hierarchical_resolution: bool,
        semantic_ranker: Option<Arc<FdcSemanticRanker>>,
    ) -> Self {
        let term_to_id = intern_terms(&signatures.sig_terms);
        let term_count = term_to_id.len();
        let sig_term_ids = build_sig_term_ids(&signatures.sig_terms, &term_to_id);
        let (code_names, index_by_id) = build_index_by_id(&sig_term_ids, term_count);
        let idf_by_id = build_idf_by_id(&sig_term_ids, term_count);
        let (sig_norm, sig_idf_norm) = build_norms(&sig_term_ids, &idf_by_id);
        let (source_term_ids, own_idf_by_id) =
            build_source_term_ids(&signatures.source_terms, &term_to_id, term_count);

        FdcMatcher {
            stop_threshold,
            score_mode,
            use_hierarchical_resolution,
            semantic_ranker,
            lexicon,
            frame,
            term_to_id,
            sig_term_ids,
            code_names,
            index_by_id,
            idf_by_id,
            sig_norm,
            sig_idf_norm,
            source_term_ids,
            own_idf_by_id,
        }
    }

    /// Score `code`'s overlap with the interned `bag` under the active
    /// `score_mode`. The numerator is summed over the overlap in sorted TermID
    /// order (== sorted String order by construction). Returns 0.0 when there is
    /// no overlap.
    fn score(&self, code: &str, bag: &InternedBag) -> f64 {
        let term_ids = match self.sig_term_ids.get(code) {
            Some(ids) => ids,
            None => return 0.0,
        };
        // term_ids is sorted by TermID (== String order), and the filter keeps
        // that order. The f64 sums below run in this order, which is what makes
        // them deterministic.
        let overlap: Vec<usize> = term_ids
            .iter()
            .filter(|&&id| bag.contains_key(&id))
            .copied()
            .collect();

        let mut num = 0.0f64;
        match self.score_mode {
            ScoreMode::Raw | ScoreMode::Cosine => {
                // Raw numerator: Σ bag[t] over the overlap.
                for &id in &overlap {
                    num += *bag.get(&id).unwrap_or(&0) as f64;
                }
            }
            ScoreMode::Idf | ScoreMode::IdfCosine => {
                // IDF-weighted numerator: Σ bag[t]·idf(t) over the overlap.
                for &id in &overlap {
                    let n = *bag.get(&id).unwrap_or(&0) as f64;
                    // id is guaranteed to be in range (built from sig_term_ids
                    // which was built from term_to_id covering all sig terms).
                    let w = self.idf_by_id.get(id).copied().unwrap_or(0.0);
                    num += n * w;
                }
            }
        }
        match self.score_mode {
            ScoreMode::Raw | ScoreMode::Idf => num,
            ScoreMode::Cosine => {
                let d = self.sig_norm.get(code).copied().unwrap_or(0.0);
                if d > 0.0 {
                    num / d
                } else {
                    num
                }
            }
            ScoreMode::IdfCosine => {
                let d = self.sig_idf_norm.get(code).copied().unwrap_or(0.0);
                if d > 0.0 {
                    num / d
                } else {
                    num
                }
            }
        }
    }

    /// The RAW integer overlap Σ bag[t] over (bag ∩ sig), used for the
    /// mode-independent descent cutoff comparison (stop_threshold). Iterates
    /// the signature's TermID Vec and checks each in the interned bag — O(K)
    /// where K is signature size (typically 5–20).
    fn raw_overlap(&self, code: &str, bag: &InternedBag) -> usize {
        let term_ids = match self.sig_term_ids.get(code) {
            Some(ids) => ids,
            None => return 0,
        };
        let mut o = 0usize;
        for &id in term_ids {
            if let Some(&n) = bag.get(&id) {
                o += n;
            }
        }
        o
    }

    fn owned_evidence(&self, code: &str, bag: &InternedBag) -> OwnedEvidence {
        let Some(sources) = self.source_term_ids.get(code) else {
            return OwnedEvidence {
                code: code.to_owned(),
                score: 0.0,
                distinct_terms: 0,
                trusted_terms: 0,
                source_count: 0,
            };
        };
        let mut score = 0.0f64;
        let mut matched: std::collections::HashSet<usize> = std::collections::HashSet::new();
        let mut trusted: std::collections::HashSet<usize> = std::collections::HashSet::new();
        let mut source_count = 0usize;

        let mut add = |ids: &[usize], source_weight: f64, is_trusted: bool| -> bool {
            let mut found = false;
            for id in ids {
                if !bag.contains_key(id) {
                    continue;
                }
                let weight = self.own_idf_by_id.get(*id).copied().unwrap_or(0.0);
                if weight <= 0.0 {
                    continue;
                }
                score += source_weight * weight;
                matched.insert(*id);
                if is_trusted {
                    trusted.insert(*id);
                }
                found = true;
            }
            found
        };

        if add(&sources.label, 6.0, true) {
            source_count += 1;
        }
        if add(&sources.alias, 4.0, true) {
            source_count += 1;
        }
        if add(&sources.title, 3.0, true) {
            source_count += 1;
        }
        if add(&sources.article, 0.25, false) {
            source_count += 1;
        }
        OwnedEvidence {
            code: code.to_owned(),
            score,
            distinct_terms: matched.len(),
            trusted_terms: trusted.len(),
            source_count,
        }
    }

    fn is_main_class(code: &str) -> bool {
        let bytes = code.as_bytes();
        bytes.len() == 3
            && bytes.iter().all(u8::is_ascii_digit)
            && bytes[1] == b'0'
            && bytes[2] == b'0'
    }

    fn precision_is_supported(&self, evidence: &OwnedEvidence) -> bool {
        let depth = self.frame.ancestors(&evidence.code).len();
        if depth <= 2 {
            evidence.trusted_terms >= 1
                || evidence.distinct_terms >= 2
                || (Self::is_main_class(&evidence.code) && evidence.distinct_terms >= 1)
        } else {
            evidence.distinct_terms >= 2
                && evidence.trusted_terms >= 1
                && evidence.score >= MINIMUM_TRUSTED_EVIDENCE_SCORE
        }
    }

    fn broad_fallback(&self, code: &str) -> String {
        self.frame
            .ancestors(code)
            .into_iter()
            .rev()
            .find(|ancestor| Self::is_main_class(ancestor))
            .unwrap_or_else(|| "000".to_owned())
    }

    fn common_ancestor(&self, lhs: &str, rhs: &str) -> String {
        let mut left = self.frame.ancestors(lhs);
        left.push(lhs.to_owned());
        let mut right = self.frame.ancestors(rhs);
        right.push(rhs.to_owned());
        let mut common = "000".to_owned();
        for (a, b) in left.iter().zip(right.iter()) {
            if a != b {
                break;
            }
            common = a.clone();
        }
        common
    }

    fn fuse_semantic(
        &self,
        result: (Option<String>, Option<String>),
        text: &str,
        concept_bag: &ConceptBag,
    ) -> (Option<String>, Option<String>) {
        if !self.use_hierarchical_resolution {
            return result;
        }
        let Some(semantic_ranker) = &self.semantic_ranker else {
            return result;
        };
        let lexical_code = result.0.as_deref().unwrap_or("000");
        if lexical_code != "000" && self.has_reviewed_alias_evidence(lexical_code, concept_bag) {
            return result;
        }
        let candidates = semantic_ranker.rank(text, semantic_ranker.metadata.code_count);
        let Some(decision) =
            semantic_ranker.hierarchy_decision_from_candidates(&candidates, &self.frame)
        else {
            return result;
        };
        let lexical_main = if Self::is_main_class(lexical_code) {
            lexical_code.to_owned()
        } else {
            self.frame
                .ancestors(lexical_code)
                .into_iter()
                .rev()
                .find(|ancestor| Self::is_main_class(ancestor))
                .unwrap_or_else(|| "000".to_owned())
        };
        if lexical_code != "000" && lexical_main == decision.main_class {
            return result;
        }
        if lexical_code != "000" && self.has_reviewed_alias_evidence(lexical_code, concept_bag) {
            return result;
        }
        if lexical_code != "000" {
            if let (Some(top), Some(lexical_candidate)) = (
                candidates.first(),
                candidates
                    .iter()
                    .find(|candidate| candidate.code == lexical_code),
            ) {
                if lexical_candidate.score * 3 >= top.score * 2 {
                    return result;
                }
            }
        }
        (Some(decision.code), None)
    }

    fn has_reviewed_alias_evidence(&self, code: &str, bag: &ConceptBag) -> bool {
        let Some(sources) = self.source_term_ids.get(code) else {
            return false;
        };
        if sources.alias.is_empty() {
            return false;
        }
        bag.keys().any(|term| {
            self.term_to_id
                .get(term)
                .map(|id| sources.alias.contains(id))
                .unwrap_or(false)
        })
    }

    fn hierarchical_resolution(
        &self,
        candidates: &[String],
        bag: &InternedBag,
        concept_bag: &ConceptBag,
    ) -> (Option<String>, Option<String>) {
        let mut ranked: Vec<OwnedEvidence> = candidates
            .iter()
            .map(|code| self.owned_evidence(code, bag))
            .filter(|evidence| evidence.score > 0.0)
            .collect();
        ranked.sort_by(|a, b| {
            b.trusted_terms
                .cmp(&a.trusted_terms)
                .then_with(|| b.distinct_terms.cmp(&a.distinct_terms))
                .then_with(|| b.source_count.cmp(&a.source_count))
                .then_with(|| b.score.total_cmp(&a.score))
                .then_with(|| a.code.cmp(&b.code))
        });

        let Some(winner) = ranked.first() else {
            return (Some("000".to_owned()), None);
        };
        let mut chosen = if self.precision_is_supported(winner) {
            winner.code.clone()
        } else if winner.trusted_terms == 0 {
            "000".to_owned()
        } else {
            self.broad_fallback(&winner.code)
        };
        if let Some(runner_up) = ranked.get(1) {
            if winner.trusted_terms == runner_up.trusted_terms
                && winner.distinct_terms == runner_up.distinct_terms
                && winner.score < runner_up.score * MINIMUM_BRANCH_DOMINANCE_RATIO
            {
                chosen = self.common_ancestor(&winner.code, &runner_up.code);
            }
        }
        if chosen == "000" {
            return (Some(chosen), None);
        }
        let qid = self.dominant_qid(concept_bag, &chosen, bag);
        (Some(chosen), qid)
    }

    /// Encode `text` to an FDC code. Hierarchy mode returns `000` for nonempty
    /// unresolved text; matchers built without hierarchical resolution return None.
    pub fn encode(&self, text: &str) -> Option<String> {
        self.encode_anchor(text).0
    }

    /// Encode `text` and surface the dominant concept Q-ID.
    /// Returns (code, conceptQID).
    /// `code` is `000` for Generalities/unclassified in hierarchy mode.
    /// `conceptQID` is the highest-weighted Wikidata Q-ID in the bag, or None.
    pub fn encode_anchor(&self, text: &str) -> (Option<String>, Option<String>) {
        if text.trim().is_empty() {
            return (None, None);
        }
        if let Some(special_code) = special_classification(text) {
            return if self.use_hierarchical_resolution {
                (Some(special_code.to_owned()), None)
            } else {
                (None, None)
            };
        }
        // Read the LIVE process-global word-class table (cookbook §1.3/§2.2):
        // a post-reduce live swap is observed here in-session. The `Arc` is cloned
        // once (brief read-lock) and the bag build runs against the immutable
        // snapshot, so there is no torn read.
        let table = crate::word_class_table::global_table();
        let bag = build_encoder_bag(text, &self.lexicon, &table);
        let result = self.fuse_semantic(self.encode_from_bag(&bag), text, &bag);
        if self.use_hierarchical_resolution && result.0.is_none() {
            (Some("000".to_owned()), None)
        } else {
            result
        }
    }

    /// Non-recording variant of `encode_anchor`.
    ///
    /// Identical FDC code and Q-ID result to `encode_anchor`. Novel tokens
    /// encountered while building the concept bag are NOT accumulated into
    /// `SHARED_NOVEL_CACHE`, so user-memory content classified here does not
    /// leak plaintext tokens to the pool pipeline.
    ///
    /// Called from `Fdc::encode_anchor_no_record` → `capture_with_mode` in
    /// GeniusLocusKit `intake.rs`.
    pub fn encode_anchor_no_record(&self, text: &str) -> (Option<String>, Option<String>) {
        if text.trim().is_empty() {
            return (None, None);
        }
        if let Some(special_code) = special_classification(text) {
            return if self.use_hierarchical_resolution {
                (Some(special_code.to_owned()), None)
            } else {
                (None, None)
            };
        }
        let table = crate::word_class_table::global_table();
        // Non-recording bag build: SHARED_NOVEL_CACHE.record is not called for
        // novel tokens, so no user-memory content leaks to the pool pipeline.
        let bag = crate::concept_bag::build_encoder_bag_no_record(text, &self.lexicon, &table);
        let result = self.fuse_semantic(self.encode_from_bag(&bag), text, &bag);
        if self.use_hierarchical_resolution && result.0.is_none() {
            (Some("000".to_owned()), None)
        } else {
            result
        }
    }

    /// Score a pre-built concept bag against the FDC signatures (Steps 4–5)
    /// and return the best matching code + dominant Q-ID.
    ///
    /// Converts the String-keyed ConceptBag to a usize-keyed InternedBag once,
    /// then all scoring and overlap operations use usize-keyed lookups. Terms
    /// absent from the codebook (no TermID) are silently dropped from the
    /// interned bag — they cannot match any signature.
    fn encode_from_bag(&self, bag: &ConceptBag) -> (Option<String>, Option<String>) {
        if bag.is_empty() {
            return if self.use_hierarchical_resolution {
                (Some("000".to_owned()), None)
            } else {
                (None, None)
            };
        }

        // Terms absent from the codebook have no TermID and are silently
        // dropped: they match no signature entry.
        let mut interned_bag: InternedBag = HashMap::with_capacity(bag.len());
        for (term, &count) in bag {
            if let Some(&id) = self.term_to_id.get(term.as_str()) {
                *interned_bag.entry(id).or_insert(0) += count;
            }
        }

        if interned_bag.is_empty() {
            return if self.use_hierarchical_resolution {
                (Some("000".to_owned()), None)
            } else {
                (None, None)
            };
        }

        // Step 4 — match + score (§5.2/§5.3). The usize-keyed inverted index
        // gives the set of candidate codes (any code sharing ≥1 bag term); each
        // candidate is then scored under the active mode. For Raw the score is
        // exactly Σ bag[t] (integers held in f64 — comparisons are exact).
        let mut candidate_set: std::collections::HashSet<String> = std::collections::HashSet::new();
        for (&term_id, _) in &interned_bag {
            // term_id is guaranteed in-range: it came from term_to_id which
            // was built over the same domain as index_by_id.
            if let Some(code_indices) = self.index_by_id.get(term_id) {
                for &code_index in code_indices {
                    candidate_set.insert(self.code_names[code_index].clone());
                }
            }
        }

        if candidate_set.is_empty() {
            return if self.use_hierarchical_resolution {
                (Some("000".to_owned()), None)
            } else {
                (None, None)
            };
        }

        // Sorted so the scan order is deterministic regardless of HashSet
        // hashing. This matters for the normalized modes: two codes can carry
        // equal (or float-rounding-equal) scores, and the lowest-code tie-break
        // only holds if the scan visits codes in a fixed order.
        let mut candidates: Vec<String> = candidate_set.into_iter().collect();
        candidates.sort();

        if self.use_hierarchical_resolution {
            return self.hierarchical_resolution(&candidates, &interned_bag, bag);
        }

        let mut score_by_code: HashMap<String, f64> = HashMap::with_capacity(candidates.len());
        for code in &candidates {
            score_by_code.insert(code.clone(), self.score(code, &interned_bag));
        }

        // argmax: highest score, ties broken by lowest code lexicographically.
        let mut node = String::new();
        let mut node_score = -f64::MAX;
        for code in &candidates {
            let s = score_by_code.get(code).copied().unwrap_or(0.0);
            if s > node_score || (s == node_score && (node.is_empty() || code < &node)) {
                node = code.clone();
                node_score = s;
            }
        }

        // Tie-count guard (MAX_TIED_WINNERS_FOR_CLASSIFICATION): more tied
        // winners than the cap means no discriminating signal, so the result is
        // UNRESOLVED rather than a tie-break pick.
        let tied_count = candidates
            .iter()
            .filter(|c| score_by_code.get(*c).copied().unwrap_or(0.0) == node_score)
            .count();
        if tied_count > MAX_TIED_WINNERS_FOR_CLASSIFICATION {
            return (None, None); // too many tied winners — no discriminating signal
        }

        // Step 5 — frame descent (§6.1). A child must clear the RAW overlap
        // cutoff (mode-independent) to be a candidate; among those, the highest
        // mode score wins (ties -> lowest code). Scoring the descent under the
        // same mode as the argmax keeps both on one footing.
        loop {
            let children = self.frame.children(&node);
            let mut best: Option<String> = None;
            let mut best_score = 0.0f64;

            for child in children {
                if self.sig_term_ids.get(&child.code).is_none() {
                    continue;
                }
                if self.raw_overlap(&child.code, &interned_bag) < self.stop_threshold {
                    continue;
                }
                let s = self.score(&child.code, &interned_bag);
                if best.is_none()
                    || s > best_score
                    || (s == best_score && child.code < *best.as_ref().unwrap())
                {
                    best = Some(child.code.clone());
                    best_score = s;
                }
            }

            match best {
                Some(next) => node = next,
                None => break,
            }
        }

        let qid = self.dominant_qid(bag, &node, &interned_bag);
        (Some(node), qid)
    }

    /// Highest-count Q-ID in `bag` that also supports the winning code.
    /// Unresolved text returns no Q-ID, and a code never borrows an incidental
    /// Q-ID from another part of the bag.
    fn dominant_qid(
        &self,
        bag: &ConceptBag,
        code: &str,
        interned_bag: &InternedBag,
    ) -> Option<String> {
        let supporting_ids = self.sig_term_ids.get(code)?;
        let mut best: Option<String> = None;
        let mut best_n = 0usize;
        for (k, &n) in bag {
            if !k.starts_with('Q') {
                continue;
            }
            let Some(&id) = self.term_to_id.get(k.as_str()) else {
                continue;
            };
            if !supporting_ids.contains(&id) || !interned_bag.contains_key(&id) {
                continue;
            }
            if n > best_n || (n == best_n && (best.is_none() || k < best.as_ref().unwrap())) {
                best = Some(k.clone());
                best_n = n;
            }
        }
        best
    }
}
