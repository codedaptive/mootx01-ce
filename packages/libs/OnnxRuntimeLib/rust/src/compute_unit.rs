#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComputeUnit {
    NeuralEngine,
    Gpu,
    Cpu,
}
