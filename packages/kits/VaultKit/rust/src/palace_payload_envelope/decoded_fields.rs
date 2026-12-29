/// One decoded four-noun envelope: the verbatim body with the envelope
/// stripped, plus the recovered per-noun field map (empty when the content
/// carried no envelope).
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedFields {
    /// The native text with the fenced envelope removed and surrounding
    /// whitespace trimmed.
    pub body: String,
    /// The recovered per-noun envelope-field map (empty when none present).
    pub fields: std::collections::BTreeMap<String, serde_json::Value>,
}
