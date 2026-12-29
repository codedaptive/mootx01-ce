use super::*;

// `PartialEq` without `Eq`: the two confidences are `f64`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct KGFactTemplatePayload {
    pub template: String,
    #[serde(default, skip_serializing_if="Option::is_none")] pub variant: Option<String>,
    pub parent: String,
    pub fields: BTreeMap<String,String>,
    #[serde(default, skip_serializing_if="Option::is_none")] pub conversation_date: Option<String>,
    #[serde(default, skip_serializing_if="Option::is_none")] pub speaker: Option<String>,
    #[serde(rename="sourceRowID")] pub source_row_id: String,
    pub library_digest: String,
    /// The producing template's library bit (ADR-037), kept so the stored
    /// value round-trips the extraction payload exactly; `None` for values
    /// written before template bits existed. Omitted from JSON when `None`.
    #[serde(default, skip_serializing_if="Option::is_none", deserialize_with="swift_optional_int")] pub bit: Option<i64>,
    /// The fact's confidence as extracted (contract 2.0.0 C17): the judge's
    /// confidence, else the parser's fixed 0.5. `None` for values written
    /// before confidences were stored; omitted from JSON when `None`.
    #[serde(default, skip_serializing_if="Option::is_none")] pub confidence: Option<f64>,
    /// The finder list entry's confidence (contract 2.0.0 C16). JSON key
    /// `finder_confidence`; omitted when `None`.
    #[serde(default, rename="finder_confidence", skip_serializing_if="Option::is_none")] pub finder_confidence: Option<f64>,
}
