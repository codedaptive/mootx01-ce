//! `identity_input`: the text a selected extractor's execution identity hashes.
use fact_extraction_kit_providers::FactJudgePackage;

/// The text a selected extractor's execution identity hashes: unchanged
/// without a judge, so a judge-off estate never re-extracts; with a judge,
/// its package identity is appended, so adding or changing the judge
/// re-extracts.
pub(in crate::process_model_runtime) fn identity_input(base: String, judge: Option<&FactJudgePackage>) -> String {
    match judge {
        Some(judge) => format!("{base}\n{}", judge.identity),
        None => base,
    }
}
