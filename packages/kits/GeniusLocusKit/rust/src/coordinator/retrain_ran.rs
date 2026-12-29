use super::*;

pub(crate) struct RetrainRan {
    pub(crate) span: DerivedRebuildSpanToken,
    pub(crate) outcome: Result<bool, corpus_kit::error::CorpusKitError>,
    pub(crate) provider_train: Result<(), ProviderTrainingStop>,
    pub(crate) progress: Option<RebuildProgress>,
}
