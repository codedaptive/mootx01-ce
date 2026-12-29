#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateOpening {
    pub federate: bool,
    pub seed_charters: bool,
    pub encoder_compute_units: genius_locus_kit::EncoderComputeUnits,
    pub install_key_backup: Option<persistence_kit::InstallKeyBackup>,
    pub residency_hint: persistence_kit::ResidencyHint,
}
