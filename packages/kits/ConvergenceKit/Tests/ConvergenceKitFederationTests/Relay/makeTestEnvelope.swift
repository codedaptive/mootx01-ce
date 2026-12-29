// makeTestEnvelope.swift — ConvergenceKitFederationTests
// Builds the signed test envelope the relay conformance suites send.

import Foundation
import SubstrateTypes
import ConvergenceKit
@testable import ConvergenceKitFederation

// MARK: - Test identity helpers

/// Build a minimal self-signed test SignedEnvelope from a given LocalIdentity.
/// The payload is a single empty `[SyncRecord]` JSON array (valid syncRecordBatch).
func makeTestEnvelope(
    sender: LocalIdentity,
    hlcSeed: Int64 = 1_000_000_000
) throws -> SignedEnvelope {
    let records: [SyncRecord] = []
    let payload = try JSONEncoder().encode(records)
    // PackedHLC requires wrapping through HLC (no memberwise init; only init(_ hlc: HLC)).
    let batchHLC = PackedHLC(HLC(physicalTime: hlcSeed, logicalCount: 0, nodeID: 7))
    let sigBytes = envelopeSigningBytes(
        senderPublicKey: sender.publicKey,
        payloadKind: .syncRecordBatch,
        payload: payload,
        hlc: batchHLC
    )
    let signature = try sender.sign(sigBytes)
    return SignedEnvelope(
        senderPublicKey: sender.publicKey,
        payloadKind: .syncRecordBatch,
        payload: payload,
        signature: signature,
        hlc: batchHLC
    )
}
