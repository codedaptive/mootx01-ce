use serde::{Deserialize, Serialize};

use crate::canonical_fact::CanonicalFactValue;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapedFactCandidate {
    pub candidate: crate::FactCandidate,
    pub canonical_value: CanonicalFactValue,
    /// Which judge decided the candidate (`Local` when no judge did). The host
    /// records it on the stored fact (KGFact operational bit 16). Serialized as
    /// `judgeSource` only when it is `jev`, so a local candidate carries no key
    /// and stays byte-compatible with existing encodings; an absent key reads
    /// `Local`. Swift twin: `ShapedFactCandidate.judgeSource`.
    #[serde(default, skip_serializing_if = "crate::FactJudgeSource::is_local")]
    pub judge_source: crate::FactJudgeSource,
}
