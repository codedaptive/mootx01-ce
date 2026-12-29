use crate::ComputeUnit;

impl ComputeUnit {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::NeuralEngine => "neural-engine",
            Self::Gpu => "gpu",
            Self::Cpu => "cpu",
        }
    }
}

#[cfg(test)]
#[path = "compute_unit_label_tests.rs"]
mod tests;
