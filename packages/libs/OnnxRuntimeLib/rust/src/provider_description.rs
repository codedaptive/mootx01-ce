use std::collections::BTreeMap;

use crate::core_ml_compute_units::CoreMlComputeUnits;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ProviderDescription {
    CoreMl { compute_units: CoreMlComputeUnits, cache_dir: String },
    VitisAi { options: BTreeMap<String, String> },
    Qnn,
    OpenVinoNpu,
    DirectMl,
    Cuda,
    MiGraphX,
    Cpu,
}
