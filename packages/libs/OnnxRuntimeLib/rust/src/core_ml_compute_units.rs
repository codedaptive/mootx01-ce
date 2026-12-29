#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CoreMlComputeUnits {
    CpuAndNeuralEngine,
    CpuAndGpu,
}
