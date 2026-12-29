//! The judge candidate a test row's claim string names. The integration and
//! validation programs both include this file by `#[path]`; it is no test
//! target of its own. Swift twin: `JudgeClaim.candidate` in
//! `Tests/FactExtractionKitTestSupport/JudgeClaim.swift`.

use fact_extraction_kit::FactJudgeCandidate;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The candidate a claim string `{"fields": {...}, "template": "..."}`
/// names, with no variant: the path the reference cases were scored on.
pub fn judge_candidate(claim: &str) -> FactJudgeCandidate {
    #[derive(Deserialize)]
    struct Claim { template: String, fields: BTreeMap<String, String> }
    let claim: Claim = serde_json::from_str(claim).expect("claim is invalid");
    FactJudgeCandidate { template: claim.template, variant: None, fields: claim.fields }
}
