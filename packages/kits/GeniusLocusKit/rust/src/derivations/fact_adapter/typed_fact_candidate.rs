//! `TypedFactCandidate`: one grounded typed candidate in the progress checkpoint.

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all="camelCase")]
pub(crate) struct TypedFactCandidate {
    pub candidate: fact_extraction_kit::GroundedFactCandidate,
    pub canonical_value: fact_extraction_kit::CanonicalFactValue,
    /// Which judge decided the candidate; the stored fact's bit 16. The
    /// progress checkpoint writes it under `judgeSource` only when it is not
    /// `Local`; an absent key reads `Local`.
    #[serde(default, skip_serializing_if = "fact_extraction_kit::FactJudgeSource::is_local")]
    pub judge_source: fact_extraction_kit::FactJudgeSource,
}
