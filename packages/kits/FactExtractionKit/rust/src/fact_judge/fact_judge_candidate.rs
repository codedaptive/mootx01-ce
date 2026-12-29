use std::collections::BTreeMap;

/// One candidate fact the judge scores: the filled template payload's
/// template, its variant (`None` for a flattened library, which has none) and
/// its fields. The judge never sees the projected triple, because the
/// template and its fields are what the judge model is trained on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactJudgeCandidate {
    pub template: String,
    pub variant: Option<String>,
    pub fields: BTreeMap<String, String>,
}
