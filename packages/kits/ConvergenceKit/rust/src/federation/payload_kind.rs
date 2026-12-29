use super::*;

// ----- PayloadKind -----

/// Discriminator for the opaque payload carried by `SignedEnvelope`.
/// The single-byte tag is embedded in the canonical signing bytes so the
/// receiver knows how to decode the payload without ambiguity.
///
/// Variants are assigned stable byte values; never reuse a value.
/// `SyncRecordBatch` (0x01) is the only data-plane variant implemented.
/// `FieldWriteEventBatch` (0x02) is reserved and not implemented.
/// `PairingProposal` (0x10) and `PairingAcceptance` (0x11) are
/// control-plane extension points, silently ignored by `pull()` (handled
/// out-of-band in `pair()`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum PayloadKind {
    /// A JSON-encoded array of `SyncRecord` values. The only data payload implemented.
    SyncRecordBatch = 0x01,
    // FieldWriteEventBatch = 0x02 is reserved. Do not assign 0x02 to anything else.
    /// Ed25519-signed pairing proposal. Silently ignored by `pull()`;
    /// handled out-of-band in `pair()`.
    PairingProposal = 0x10,
    /// Ed25519-signed pairing acceptance. Silently ignored by `pull()`;
    /// handled out-of-band in `pair()`.
    PairingAcceptance = 0x11,
}
