// EstateCoordinator::expand_wing_lexicon_query: a query expanded with a wing lexicon's neighbour terms.

use std::collections::{BTreeMap, BTreeSet};

use crate::signal_read::SignalReadError;
use crate::{EstateCoordinator, EstateHandle};
use crate::wing_lexicon_expansion::WingLexiconExpansion;
use corpus_kit::tokenizer::default_keyword_tokens;
use substrate_ml::ppmi::PPMINeighbour;

impl EstateCoordinator {
    pub fn expand_wing_lexicon_query(&self, handle: &EstateHandle, query: &str,
                                     wing_id: &str, max_expansion_terms: usize,
                                     max_utf8_bytes: usize) -> Result<crate::wing_lexicon_expansion::WingExpandedQuery, SignalReadError> {
        if max_expansion_terms == 0 {
            return Ok(WingLexiconExpansion::expand(query, &BTreeMap::new(), None, 0, max_utf8_bytes));
        }
        let mut neighbours = BTreeMap::new();
        let mut generation: Option<String> = None;
        let seeds: BTreeSet<_> = default_keyword_tokens(query).into_iter().collect();
        for seed in seeds {
            let read = self.query_wing_lexicon(handle, wing_id, &seed, 32)?;
            if read.read_receipt.availability != "available" { continue; }
            if generation.is_some() && generation != read.read_receipt.generation { continue; }
            generation = read.read_receipt.generation;
            neighbours.insert(seed, read.items.into_iter().map(|item| PPMINeighbour {
                term_id: item.id, score: item.score,
            }).collect());
        }
        Ok(WingLexiconExpansion::expand(query, &neighbours, generation.as_deref(),
            max_expansion_terms, max_utf8_bytes))
    }
}
