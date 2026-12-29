use super::PalaceEnvelopePayload;

/// One decoded drawer: the verbatim body with the envelope stripped, plus the
/// recovered payload (`None` when the content carried no envelope).
#[derive(Debug, Clone, PartialEq)]
pub struct Decoded {
    /// The note prose with the fenced envelope removed and surrounding
    /// whitespace trimmed.
    pub body: String,
    /// The recovered unmappable-field record, or `None` when absent.
    pub payload: Option<PalaceEnvelopePayload>,
}
