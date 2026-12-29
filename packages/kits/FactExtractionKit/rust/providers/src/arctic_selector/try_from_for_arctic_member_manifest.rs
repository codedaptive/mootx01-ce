//! `ArcticMemberManifest` from its raw manifest: the member checks.
use super::raw_arctic_member_manifest::RawArcticMemberManifest;
use super::{ArcticMemberManifest, ARCTIC_MEMBER_ARCHITECTURE};

impl TryFrom<RawArcticMemberManifest> for ArcticMemberManifest {
    type Error = &'static str;

    fn try_from(raw: RawArcticMemberManifest) -> Result<Self, Self::Error> {
        let head_valid = raw.heads.keys().eq(["categories"].iter()) && {
            let head = &raw.heads["categories"];
            head.kind == "multilabel"
                && !head.labels.is_empty()
                && head.labels.iter().collect::<std::collections::BTreeSet<_>>().len() == head.labels.len()
                && head.labels.iter().all(|l| !l.is_empty())
        };
        if raw.architecture != ARCTIC_MEMBER_ARCHITECTURE
            || !head_valid
            || raw.head_hidden_size == 0
            || !(raw.temperature.is_finite() && raw.temperature > 0.0)
        {
            return Err("invalid Arctic finder member");
        }
        Ok(Self {
            sequence_lengths: raw.effective_sequence_lengths()?,
            schema_version: raw.schema_version,
            architecture: raw.architecture,
            heads: raw.heads,
            head_hidden_size: raw.head_hidden_size,
            temperature: raw.temperature,
            output: raw.output,
        })
    }
}
