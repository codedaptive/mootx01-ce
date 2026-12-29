use crate::brain::anomaly_flag_sweep::AnomalyContainer;

pub(crate) enum ChestRebinStep {
    Settled(String),
    Rebinned(String, Vec<AnomalyContainer>),
}
