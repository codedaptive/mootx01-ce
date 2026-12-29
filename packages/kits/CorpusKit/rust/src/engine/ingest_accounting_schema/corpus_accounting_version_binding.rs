#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CorpusAccountingVersionBinding {
    pub(crate) model_version: String,
    pub(crate) codec_identity: Vec<u8>,
}
