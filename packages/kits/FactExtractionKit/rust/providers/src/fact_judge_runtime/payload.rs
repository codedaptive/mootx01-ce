use fact_extraction_kit::FactJudgeCandidate;
use std::collections::BTreeMap;

/// The payload a score request carries in its text, as sorted-key JSON (the
/// Swift twin's `JSONEncoder` with `.sortedKeys` writes the same keys).
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Payload {
    pub(crate) fields: BTreeMap<String, String>,
    pub(crate) span_text: String,
    pub(crate) template: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) variant: Option<String>,
}

impl Payload {
    pub(crate) fn text(candidate: &FactJudgeCandidate, span_text: &str) -> String {
        serde_json::to_string(&Payload { fields: candidate.fields.clone(), span_text: span_text.into(),
            template: candidate.template.clone(), variant: candidate.variant.clone() }).expect("strings serialize")
    }
}
