// bm25_failure: a CorpusKit BM25 read failure as the verb surface reports it.

use crate::coordinator::VerbDispatchError;
use crate::verbs::lexicon::VerbError;

/// A CorpusKit BM25 read failure as the verb surface reports it.
pub(crate) fn bm25_failure(verb: &str, error: corpus_kit::CorpusKitError) -> VerbDispatchError {
    VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
        verb: verb.to_string(),
        reason: format!("CorpusKit BM25 read failed: {error}"),
    })
}
