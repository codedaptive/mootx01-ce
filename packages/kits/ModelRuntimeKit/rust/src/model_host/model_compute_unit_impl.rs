use super::ModelComputeUnit;

impl ModelComputeUnit {
    /// Every unit, in ladder order.
    pub const ALL: [ModelComputeUnit; 3] = [Self::NeuralEngine, Self::Gpu, Self::Cpu];

    /// The wire spelling: `neural-engine`, `gpu`, `cpu`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NeuralEngine => "neural-engine",
            Self::Gpu => "gpu",
            Self::Cpu => "cpu",
        }
    }

    /// The unit `name` spells (`as_str`); none for any other text.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|unit| unit.as_str() == name)
    }

    /// The units a load preferring `self` tries, in order: `self`, then every
    /// later unit of neural-engine, gpu, cpu. Swift twin: `ModelComputeUnit.fallbackOrder`.
    pub fn fallback_order(self) -> Vec<ModelComputeUnit> {
        Self::ALL.into_iter().skip_while(|unit| *unit != self).collect()
    }

    pub fn unit_below(self) -> Option<ModelComputeUnit> {
        Self::ALL.into_iter().skip_while(|unit| *unit != self).nth(1)
    }
}
