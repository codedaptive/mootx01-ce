/// A set call: `{kind, level}`, each required and checked against its values
/// (`kind` first).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2FactQualityLevelSetRequest {
    pub kind: String,
    pub level: String,
}
