/// Which judge decided a stored candidate. A candidate no judge decided is
/// `Local`: the on-device chain's confidence stands. Swift twin: `FactJudgeSource`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FactJudgeSource {
    /// The on-device judge, or no judge.
    #[default]
    Local,
    /// The cloud Jev judge (TypeSafe `jev-latest`).
    Jev,
}

impl FactJudgeSource {
    /// True for `Local`; the serde skip predicate, so a local candidate
    /// encodes as it did before the field.
    pub fn is_local(&self) -> bool { *self == Self::Local }
}
