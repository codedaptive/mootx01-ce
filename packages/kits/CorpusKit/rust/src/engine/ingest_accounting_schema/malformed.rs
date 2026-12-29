use crate::error::CorpusKitError;

pub(super) fn malformed(message: impl Into<String>) -> CorpusKitError {
    CorpusKitError::DecodingFailure(message.into())
}
