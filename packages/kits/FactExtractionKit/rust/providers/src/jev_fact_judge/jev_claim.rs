use fact_extraction_kit::FactJudgeCandidate;

/// The fact as the lab wrote it: `<template>: <field> = <value>; ...`, each
/// non-blank field once, in field-name order. Swift twin: `JevRequest.claim`.
pub fn jev_claim(candidate: &FactJudgeCandidate) -> String {
    let parts: Vec<String> = candidate
        .fields
        .iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(name, value)| format!("{name} = {value}"))
        .collect();
    format!("{}: {}", candidate.template, parts.join("; "))
}
