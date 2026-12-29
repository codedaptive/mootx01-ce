use super::TunnelKind;

impl TunnelKind {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `References` for unrecognised
    /// raw values — the safe default for the closed vocabulary because
    /// "this row points at that row" is the weakest semantic claim and
    /// surfaces an unknown future kind without overstating the
    /// relationship.
    pub fn from_raw(v: i64) -> TunnelKind {
        match v {
            0 => TunnelKind::Supersedes,
            1 => TunnelKind::References,
            2 => TunnelKind::Blocks,
            3 => TunnelKind::Validates,
            4 => TunnelKind::Contradicts,
            5 => TunnelKind::DerivesFrom,
            6 => TunnelKind::Covers,
            7 => TunnelKind::Elaborates,
            8 => TunnelKind::RespondsTo,
            9 => TunnelKind::Parent,
            _ => TunnelKind::References,
        }
    }
}
