//! `FullRecordTunnel`, one tunnel edge of the S3 full record.

/// One tunnel edge for the S3 full-record tunnels block.
pub struct FullRecordTunnel {
    /// True = outgoing (→); false = incoming (←).
    pub is_outgoing: bool,
    /// Target / source drawer UUID.
    pub other_id: String,
    /// Edge label (e.g. "relates", "precedes").
    pub label: String,
}
