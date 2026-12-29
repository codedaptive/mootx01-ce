// fact_vectors/facts_matching_text.rs — the lexical BM25 read over the visible facts.

use std::collections::HashMap;
use std::sync::Arc;

use corpus_kit::bm25_index::BM25Index;
use corpus_kit::tokenizer::Tokenizer;
use locus_kit::kg_fact::KGFact;
use uuid::Uuid;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::FactLexicalMatch;

/// A UUID whose last eight bytes are `position` big-endian: a document key
/// for the read-time BM25 index, unique per fact within one read.
fn positional_uuid(position: usize) -> Uuid {
    let mut bytes = [0u8; 16];
    bytes[8..].copy_from_slice(&(position as u64).to_be_bytes());
    Uuid::from_bytes(bytes)
}

impl EstateCoordinator {
    /// The lexical read: CorpusKit's BM25 (`BM25Index`, default parameters,
    /// the canonical keyword tokenizer) built at read time over every
    /// visible fact's `search_projection`, falling back to the whole fact
    /// (`subject + " " + predicate + " " + object`) for a fact whose
    /// projection is empty, so a hand-filed fact (no extraction metadata) is
    /// found by its subject as well as its predicate and object. Facts with
    /// no query term score nothing and are absent. Best first, ties by fact
    /// id ascending (UTF-8 byte order); `[]` for `limit == 0` or a text with
    /// no keyword token.
    ///
    /// No SQLite FTS: the SQLite backend encrypts content at rest (an FTS
    /// table would hold plaintext tokens) and the InMemory and PostgreSQL
    /// backends have none, so the product's own lexical engine is the one
    /// read by every backend.
    pub fn facts_matching_text(
        &self,
        handle: &EstateHandle,
        text: &str,
        limit: usize,
    ) -> Result<Vec<FactLexicalMatch>, GeniusLocusKitError> {
        let facts = self.visible_facts(handle)?;
        // The canonical keyword tokenizer (`default_keyword_tokens`).
        let tokenizer: Arc<dyn Tokenizer> = Arc::new(corpus_kit_providers::DeterministicTokenizer::new());
        let tokens = tokenizer.keyword_tokens(text);
        if limit == 0 || facts.is_empty() || tokens.is_empty() {
            return Ok(Vec::new());
        }
        // BM25Index keys documents by UUID; a fact id is any string, so each
        // fact gets a positional UUID for the life of this read and is mapped
        // back by it. The final order is re-derived below from score and fact
        // id, so the positional ids never decide a tie.
        let mut index = BM25Index::new(tokenizer);
        let mut fact_by_key: HashMap<Uuid, &KGFact> = HashMap::new();
        let mut documents: Vec<(Uuid, String)> = Vec::with_capacity(facts.len());
        for (position, fact) in facts.iter().enumerate() {
            let key = positional_uuid(position);
            fact_by_key.insert(key, fact);
            let body = if fact.search_projection.is_empty() {
                format!("{} {} {}", fact.subject, fact.predicate, fact.object)
            } else {
                fact.search_projection.clone()
            };
            documents.push((key, body));
        }
        index.index_documents(documents.iter().map(|(key, body)| (*key, body.as_str())));
        // k = every document, so the read ranks the whole matching set itself.
        let hits = index.top_k(documents.len(), &tokens);
        let mut matches: Vec<FactLexicalMatch> = hits
            .into_iter()
            .filter_map(|(key, hit_score)| {
                fact_by_key.get(&key).map(|fact| FactLexicalMatch {
                    fact_id: fact.id.clone(),
                    source_drawer_id: fact.source_drawer_id.clone(),
                    score: f64::from(hit_score),
                })
            })
            .collect();
        matches.sort_by(|a, b| {
            if a.score != b.score {
                return b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal);
            }
            a.fact_id.as_bytes().cmp(b.fact_id.as_bytes())
        });
        matches.truncate(limit);
        Ok(matches)
    }
}
