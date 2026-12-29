/// The tunnel review-state counts of an estate status, each one COUNT over
/// `operationalBitmap`; no tunnel row is decoded.
///
/// Every count covers every tunnel row, tombstoned rows included. On SQLite
/// and PostgreSQL each count is one SQL `COUNT`; InMemory counts by
/// select-then-len.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TunnelStateCounts {
    /// Tunnels with the retired bit (13) set.
    pub retired: usize,
    /// Tunnels with the endorsed bit (14) set.
    pub endorsed: usize,
    /// Tunnels with the contested bit (15) set.
    pub contested: usize,
    /// Tunnels whose lifecycle raw (bits 3–5) is `Proposed` (1).
    pub proposed: usize,
    /// Tunnels whose lifecycle raw (bits 3–5) is `Superseded` (2).
    pub superseded: usize,
    /// Tunnels whose lifecycle decodes as `Withdrawn`: raw 3, or an
    /// undeclared raw 4–7 (LOCUSKIT_SPEC.md: "An undeclared lifecycle raw
    /// (4-7) decodes as `TunnelLifecycle.withdrawn`").
    pub withdrawn: usize,
}
