// SignedEnvelope.swift
//
// The authenticated wire envelope for federated sync.

import Foundation
import ConvergenceKit

// MARK: - SignedEnvelope

/// The authenticated wire envelope for federated sync.
///
/// The Ed25519 signature covers `envelopeSigningBytes(...)`, not raw JSON:
/// the kind and HLC are bound into the signature, which closes the relabel and
/// replay seam, and the bytes verify identically in both ports. `pull()` skips
/// the pairing kinds and counts any other non-batch kind as a conflict.
public struct SignedEnvelope: Sendable, Codable {
    /// 32-byte Ed25519 public key of the sender.
    public let senderPublicKey: Data
    /// Discriminator for the opaque payload's type.
    public let payloadKind: PayloadKind
    /// Opaque batch bytes; a JSON `[SyncRecord]` for `.syncRecordBatch`.
    public let payload: Data
    /// Ed25519 signature over `envelopeSigningBytes(...)`.
    public let signature: Data
    /// Batch-level HLC, minted per push from the engine's shared generator. A
    /// record that carries its own HLC is not bound by it.
    public let hlc: PackedHLC

    public init(
        senderPublicKey: Data,
        payloadKind: PayloadKind,
        payload: Data,
        signature: Data,
        hlc: PackedHLC
    ) {
        self.senderPublicKey = senderPublicKey
        self.payloadKind = payloadKind
        self.payload = payload
        self.signature = signature
        self.hlc = hlc
    }
}
