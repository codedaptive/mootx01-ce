// ExpungeFenceExpectations.swift: the expunge fence tests' envelope checks and append-transaction evidence.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

/// The records of an envelope, or nil when its signature does not verify over its own bytes.
func verifiedRecords(_ envelope: SignedEnvelope) -> [SyncRecord]? {
    let signed = envelopeSigningBytes(
        senderPublicKey: envelope.senderPublicKey,
        payloadKind: envelope.payloadKind,
        payload: envelope.payload,
        hlc: envelope.hlc
    )
    guard FederationSignature.verify(envelope.signature, of: signed, by: envelope.senderPublicKey) else {
        return nil
    }
    return try? JSONDecoder().decode([SyncRecord].self, from: envelope.payload)
}

/// The records of every envelope sent to `recipient`, one array per envelope.
func sentRecords(_ relay: ExpungeFenceRelay, to recipient: Data) -> [[SyncRecord]] {
    relay.sentEnvelopes.filter { $0.recipient == recipient }.map { sent in
        guard let records = verifiedRecords(sent.envelope) else {
            Issue.record("an envelope sent to a peer does not verify over its own signing bytes")
            return []
        }
        return records
    }
}

/// Whether `error` is a transport failure.
func isTransportFailure(_ error: SyncError) -> Bool {
    if case .transportFailure = error { return true }
    return false
}

/// Positive transaction evidence, independent of when a gate is released.
func expectAppendTransaction(
    _ observations: [RowOpProbeStorage.Observation], metadataTables: Set<String> = []
) throws {
    let appendIndex = try #require(observations.firstIndex {
        $0.call.table == outboxTable && [.insert, .insertSync].contains($0.call.op)
    })
    let transactionID = try #require(observations[appendIndex].transactionID)
    let reads = observations.enumerated().filter {
        $0.element.call.table == fenceTable && [.query, .count].contains($0.element.call.op)
    }
    try #require(!reads.isEmpty, "the append must actually read the fence")
    for read in reads {
        #expect(read.element.transactionID == transactionID, "a read outside the append transaction is not a fence")
        if case .serializable? = read.element.isolation {} else { Issue.record("fence read must be serializable") }
        #expect(read.offset < appendIndex)
    }
    if case .serializable? = observations[appendIndex].isolation {} else {
        Issue.record("append must be serializable")
    }
    for table in metadataTables {
        let writes = observations.enumerated().filter {
            $0.element.call.table == table && ![.query, .count].contains($0.element.call.op)
        }
        try #require(!writes.isEmpty, "the unfenced observer must write \(table)")
        for write in writes {
            #expect(write.element.transactionID == transactionID)
            #expect(reads[0].offset < write.offset, "the fence precedes row and column HLC writes")
        }
    }
}
