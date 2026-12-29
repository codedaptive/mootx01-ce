use crate::{ComputeUnit, ListRefusal, NoProviderGap, OnnxRuntimeError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RungError {
    Gap(NoProviderGap),
    Providers(OnnxRuntimeError),
    Failed { unit: ComputeUnit, refusals: Vec<ListRefusal> },
}
