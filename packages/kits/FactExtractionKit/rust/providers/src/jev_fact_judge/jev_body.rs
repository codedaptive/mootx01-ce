use super::{jev_claim, JEV_CRITERION_FALSE, JEV_CRITERION_TRUE, JEV_INSTRUCTIONS, JEV_MODEL, JEV_QUESTION};
use fact_extraction_kit::FactJudgeCandidate;

/// The POST body: sorted-key JSON written field by field (each string through
/// serde_json's escaping), so it does not depend on the map type serde_json
/// was built with, and both ports send the same bytes. Swift twin:
/// `JevRequest.body`.
pub fn jev_body(candidate: &FactJudgeCandidate, span_text: &str, meaning: &str) -> Vec<u8> {
    let s = |text: &str| serde_json::to_string(text).expect("a string encodes");
    format!(
        "{{\"model\":{},\"questions\":{{\"{JEV_QUESTION}\":{{\"criteria\":{{\"false\":{},\"true\":{}}},\"instructions\":{},\"type\":\"noul\"}}}},\"state\":{{\"fact\":{},\"template meaning\":{},\"text\":{}}}}}",
        s(JEV_MODEL), s(JEV_CRITERION_FALSE), s(JEV_CRITERION_TRUE), s(JEV_INSTRUCTIONS),
        s(&jev_claim(candidate)), s(&format!("{}: {meaning}", candidate.template)), s(span_text)
    )
    .into_bytes()
}
