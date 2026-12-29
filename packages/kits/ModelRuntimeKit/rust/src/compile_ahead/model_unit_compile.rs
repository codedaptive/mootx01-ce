use crate::ModelComputeUnit;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompileOutcome {
    Compiled,
    AlreadyCompiled,
    NothingToCompile,
    BarredByEngineRefusal,
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelUnitCompile {
    pub model: String,
    pub unit: ModelComputeUnit,
    pub outcome: CompileOutcome,
}
