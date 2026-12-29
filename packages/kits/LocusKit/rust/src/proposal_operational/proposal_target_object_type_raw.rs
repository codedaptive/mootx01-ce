use super::ProposalTargetObjectType;

impl ProposalTargetObjectType {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a 6-bit slice. Returns `Drawer` for unrecognised raw
    /// values (raws 7–63 reserved).
    pub fn from_raw(v: i64) -> ProposalTargetObjectType {
        match v {
            0 => ProposalTargetObjectType::Drawer,
            1 => ProposalTargetObjectType::Tunnel,
            2 => ProposalTargetObjectType::Kgfact,
            3 => ProposalTargetObjectType::Association,
            4 => ProposalTargetObjectType::NoneBrandNew,
            5 => ProposalTargetObjectType::AmbientSample,
            6 => ProposalTargetObjectType::SystemState,
            _ => ProposalTargetObjectType::Drawer,
        }
    }
}
