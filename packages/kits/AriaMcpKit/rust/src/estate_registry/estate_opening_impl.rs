//! `EstateOpening`'s named openings and `for_record`.

use super::EstateOpening;

impl EstateOpening {
    pub const REGISTERED: Self = Self {
        federate: true, seed_charters: true, encoder_compute_units: genius_locus_kit::EncoderComputeUnits::DEFAULT,
        install_key_backup: None, residency_hint: persistence_kit::ResidencyHint::RamResident,
    };
    pub const TRANSIENT: Self = Self {
        federate: false, seed_charters: false, encoder_compute_units: genius_locus_kit::EncoderComputeUnits::DEFAULT,
        install_key_backup: None, residency_hint: persistence_kit::ResidencyHint::RamResident,
    };
    pub const MAINTENANCE: Self = Self {
        federate: false, seed_charters: false, encoder_compute_units: genius_locus_kit::EncoderComputeUnits::DEFAULT,
        install_key_backup: None, residency_hint: persistence_kit::ResidencyHint::RamResident,
    };

    pub fn for_record(record: &genius_locus_kit::EstateRecord) -> Self {
        let opening = match record.kind {
            genius_locus_kit::EstateRecordKind::Registered => Self::REGISTERED,
            genius_locus_kit::EstateRecordKind::Transient => Self::TRANSIENT,
        };
        Self { encoder_compute_units: crate::runtime::encoder_compute_units_for(record), ..opening }
    }
}
