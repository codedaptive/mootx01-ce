// PayloadKind.swift
//
// The SignedEnvelope payload discriminator.

// MARK: - PayloadKind

/// Discriminator for the opaque payload of a `SignedEnvelope`. The byte is
/// part of the canonical signing bytes. Byte values are stable; never reuse
/// one.
///
/// `syncRecordBatch` (0x01) is the only sync payload. The pairing kinds
/// (0x10, 0x11) are never sent over the relay: `pair(with:family:)` exchanges
/// them in-process, and `pull()` skips them. 0x02 is reserved for a
/// field-write-event batch, which is not implemented.
public enum PayloadKind: UInt8, Sendable, Codable, Hashable {
    /// A JSON-encoded array of `SyncRecord` values.
    case syncRecordBatch = 0x01
    // 0x02 is reserved for a FieldWriteEvent batch; assign it to nothing else.

    /// A JSON-encoded `PairingProposal`. Never sent on the relay; `pull()`
    /// skips it.
    case pairingProposal   = 0x10
    /// A JSON-encoded `PairingAcceptance`. Never sent on the relay; `pull()`
    /// skips it.
    case pairingAcceptance = 0x11
}
