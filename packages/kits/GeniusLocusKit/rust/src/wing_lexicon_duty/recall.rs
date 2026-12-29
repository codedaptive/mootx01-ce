// EstateCoordinator::recall_with_wing_lexicon: a scored recall over the wing-lexicon-expanded query.

use std::collections::{BTreeMap, BTreeSet};

use crate::coordinator::VerbDispatchError;
use crate::recall::{GLKRecallRequest, GLKRecallResult};
use crate::wing_lexicon_expansion::WingLexiconExpansion;
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit::tokenizer::default_keyword_tokens;
use substrate_ml::ppmi::PPMINeighbour;

impl EstateCoordinator {
    pub fn recall_with_wing_lexicon(&self, handle: &EstateHandle, mut request: GLKRecallRequest,
                                    wing_id: &str, max_expansion_terms: usize,
                                    max_utf8_bytes: usize, now_millis: i64) -> Result<GLKRecallResult, VerbDispatchError> {
        if max_expansion_terms == 0 { return self.recall_scored(handle, request, now_millis); }
        let Some(query) = request.query_text.clone().filter(|q| !q.is_empty()) else {
            return self.recall_scored(handle, request, now_millis);
        };
        let mut neighbours = BTreeMap::new();
        let mut generation: Option<String> = None;
        let seeds: BTreeSet<_> = default_keyword_tokens(&query).into_iter().collect();
        for seed in seeds {
            let Ok(read) = self.query_wing_lexicon(handle, wing_id, &seed, 32) else { continue; };
            if read.read_receipt.availability != "available" { continue; }
            if generation.is_some() && generation != read.read_receipt.generation { continue; }
            generation = read.read_receipt.generation;
            neighbours.insert(seed, read.items.into_iter().map(|item| PPMINeighbour {
                term_id: item.id, score: item.score,
            }).collect());
        }
        let expanded = WingLexiconExpansion::expand(&query, &neighbours, generation.as_deref(),
            max_expansion_terms, max_utf8_bytes);
        if !expanded.added_terms.is_empty() { request.query_text = Some(expanded.text); }
        self.recall_scored(handle, request, now_millis)
    }
}
