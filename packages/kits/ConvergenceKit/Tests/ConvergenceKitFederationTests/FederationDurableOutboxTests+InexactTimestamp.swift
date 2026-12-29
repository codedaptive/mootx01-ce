// FederationDurableOutboxTests: a queued entry with an inexact timestamp stays queued and is never sent.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension FederationDurableOutboxTests {
    // MARK: - Inexact timestamp refusal (outbox site)

    /// Outbox site (FederationSyncEngine push, the decode of each queued entry's
    /// payload). The queued payload carries 4503599627370497.5 as a timestamp. The
    /// wire rule refuses that literal, so the entry is not sent and stays queued for
    /// the next push. A float read would round the literal to 4503599627370498 and
    /// send that value.
    @Test("outboxReplayRefusesInexactTimestamp: a queued entry with an inexact timestamp stays queued and is never sent")
    func outboxReplayRefusesInexactTimestamp() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let relay = SendRecordingRelay()

        let engineA = FederationSyncEngine(relay: relay)
        let engineB = FederationSyncEngine(relay: relay)
        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineB.enable(manifest: makeManifest(), storage: storageB)
        try await engineA.pair(with: engineB,
                               family: HyperplaneFamilySpec(seed: 0x0B0E_0001))

        // Plant the entry after enable(), so the _fed_outbox table exists. The row is
        // written straight into the outbox; no local write is involved.
        let rowKey = UUID()
        let payload = Data(#"{"table":"items","event":"update","rowKey":"\#(rowKey.uuidString)","values":{"entries":{"at":{"kind":"timestamp","payload":4503599627370497.5}}},"hlc":{"physicalTime":5000,"logicalCount":0,"nodeID":1},"schemaVersion":1,"kitID":"TestKit"}"#.utf8)
        try await FedOutboxStore.append(
            entry: FedOutboxEntry(
                id: UUID(),
                tableName: "items",
                rowKey: rowKey.uuidString,
                hlcWireBytes: Data(HLC(physicalTime: 5000, logicalCount: 0, nodeID: 1).wireBytes),
                payload: payload,
                enqueuedAt: "2026-01-01T00:00:00Z"
            ),
            to: storageA,
            table: fedOutboxTableName
        )
        #expect(try await outboxCount(storageA) == 1,
                "the planted entry must be in the outbox before the push")

        let sendsBeforePush = relay.sentPayloads.count
        let receipt = try await engineA.push()

        #expect(receipt.pushed == 0,
                "a refused entry must not count as pushed, got \(receipt.pushed)")
        #expect(relay.sentPayloads.count == sendsBeforePush,
                "no envelope may be sent for an entry whose timestamp is refused")
        for sent in relay.sentPayloads {
            #expect(!String(decoding: sent, as: UTF8.self).contains("4503599627370498"),
                    "no sent envelope may carry the rounded value 4503599627370498")
        }
        #expect(try await outboxCount(storageA) == 1,
                "the refused entry must stay queued for the next push")

        try? await engineA.disable()
        try? await engineB.disable()
    }
}
