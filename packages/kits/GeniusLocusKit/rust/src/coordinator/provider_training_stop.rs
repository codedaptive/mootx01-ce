use corpus_kit::error::CorpusKitError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProviderTrainingStop {
    NotOpen,
    Failed(CorpusKitError),
}
