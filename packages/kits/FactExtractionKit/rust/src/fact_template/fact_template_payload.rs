use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// GeniusLocusKit's derivation receiver decodes this type from another
/// device's bytes, where `fields` is a dictionary position: a field added here
/// is classified in its received JSON positions (dictionary, identifier,
/// integer, text or number: Rust `received_json`, Swift `ReceivedJSON`).
// `PartialEq` without `Eq`: the two confidences are `f64`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactTemplatePayload {
    pub template: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    pub parent: String,
    pub fields: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    #[serde(rename = "sourceRowID")]
    pub source_row_id: String,
    pub library_digest: String,
    /// The producing template's permanent bit, copied from its library
    /// definition. Optional because checkpoints and accepted artifacts written
    /// before template bits existed carry none; `None` records no template.
    /// The wire form omits the key when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bit: Option<i64>,
    /// The fact's confidence (contract 2.0.0 C17): the judge's confidence
    /// when a judge package is configured, else the parser's fixed 0.5. The
    /// same value as the candidate's `FactCandidate::confidence`, kept here so
    /// the stored fact carries it exactly (the operational bitmap holds only
    /// its band). `None` for payloads written before confidences were stored;
    /// the wire form omits the key when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    /// The confidence of the selector entry that routed the span to this
    /// template (contract C16 v3), stored beside `confidence`. Wire key
    /// `finder_confidence`; omitted when `None`.
    #[serde(default, rename = "finder_confidence", skip_serializing_if = "Option::is_none")]
    pub finder_confidence: Option<f64>,
}
