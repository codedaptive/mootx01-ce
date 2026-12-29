// corpus_kit_result.rs: `CorpusKitResult`, the kit's result alias.

use super::CorpusKitError;

pub type CorpusKitResult<T> = Result<T, CorpusKitError>;
