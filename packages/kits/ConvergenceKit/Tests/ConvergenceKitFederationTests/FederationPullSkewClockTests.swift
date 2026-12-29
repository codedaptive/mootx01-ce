// FederationPullSkewClockTests.swift
//
// Pull-cycle accounting for the Federation backend.
//
// An envelope the JSON decoder refuses counts as one conflict for the whole
// envelope, and the next envelope is still applied. This is the Swift twin of
// the Rust test `undecodable_envelope_counts_one_conflict_and_next_is_applied`
// in rust/tests/federation_tests/inbound_batch.rs:90.
//
// The envelopes are signed by a paired peer and dropped in the receiver's relay
// inbox, as FederationPairingTests does, so pull() accepts the sender.

import Testing
import Foundation
import SubstrateTypes
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Helpers

/// Open InMemoryStorage with the `items` table. The Federation engine creates
/// its own side tables in enable(), so none are installed here.
private func makeClockStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
        TableDeclaration(name: "items", columns: [.uuid("id"), .text("title")], primaryKey: ["id"])
    ]))
    return storage
}

/// Manifest for the `items` table at the given sync schemaVersion.
private func makeClockManifest(schemaVersion: Int) -> SyncManifest {
    SyncManifest(kitID: "TestKit", schemaVersion: schemaVersion, zoneIdentifier: "zone-pull-clock", tables: [
        SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC)
    ])
}

/// One `items` SyncRecord in the JSON wire format (the shape the Conformance
/// tests pin). When `atSeconds` is given, the record carries an `at` column whose
/// timestamp payload is that literal, written into the JSON as-is, so a test can
/// name an exact wire value such as 9007199254740993.
private func recordJSON(schemaVersion: Int, rowKey: UUID, title: String, atSeconds: String? = nil) -> String {
    let at = atSeconds.map { #","at":{"kind":"timestamp","payload":\#($0)}"# } ?? ""
    return #"{"table":"items","event":"update","rowKey":"\#(rowKey.uuidString)","values":{"entries":{"id":{"kind":"uuid","payload":"\#(rowKey.uuidString)"},"title":{"kind":"text","payload":"\#(title)"}\#(at)}},"hlc":{"physicalTime":5000,"logicalCount":0,"nodeID":1},"schemaVersion":\#(schemaVersion),"kitID":"TestKit"}"#
}

/// A JSON array of SyncRecords, as the sender's payload carries it.
private func batchPayload(_ records: String...) -> Data {
    Data(("[" + records.joined(separator: ",") + "]").utf8)
}

/// Sign `payload` as `sender` and drop the envelope in `relay`'s inbox for the
/// receiver's key. The signature covers the canonical bytes, so pull() accepts
/// the envelope as the paired peer's.
private func inject(
    _ payload: Data,
    from sender: LocalIdentity,
    to receiverKey: Data,
    through relay: FederationRelay,
    physicalTime: Int64
) throws {
    let hlc = PackedHLC(HLC(physicalTime: physicalTime, logicalCount: 0, nodeID: 1))
    let signingBytes = envelopeSigningBytes(
        senderPublicKey: sender.publicKey,
        payloadKind: .syncRecordBatch,
        payload: payload,
        hlc: hlc
    )
    let signature = try sender.sign(signingBytes)
    try relay.send(to: receiverKey, message: SignedEnvelope(
        senderPublicKey: sender.publicKey,
        payloadKind: .syncRecordBatch,
        payload: payload,
        signature: signature,
        hlc: hlc
    ))
}

// MARK: - Tests

@Suite("Federation pull — refusal accounting")
struct FederationPullSkewClockTests {

    /// Parity twin of the Rust test `undecodable_envelope_counts_one_conflict_and_next_is_applied`.
    /// Envelope one carries
    /// a record whose `at` payload is 2^53 + 1 (9007199254740993). That literal is
    /// past 2^53, so the batch fails to decode, and the whole envelope is one
    /// conflict with none of its records applied. Envelope two carries a good
    /// record, and it is applied.
    ///
    /// The premise is checked inside the test. The same batch with 2^53 decodes,
    /// so the refusal comes from the one literal and not from a malformed batch.
    ///
    /// Breaks if the decode-failure branch in FederationSyncEngine.pull (the catch
    /// around `JSONDecoder().decode([SyncRecord].self, ...)`) drops `conflicts += 1`:
    /// the conflict count is then 0.
    @Test("S3: an envelope the decoder refuses counts one conflict, and the next envelope is still applied")
    func undecodableEnvelopeCountsOneConflictAndNextIsApplied() async throws {
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay)
        let receiver = FederationSyncEngine(relay: relay)
        let senderStorage = try await makeClockStorage()
        let receiverStorage = try await makeClockStorage()
        try await sender.enable(manifest: makeClockManifest(schemaVersion: 1), storage: senderStorage)
        try await receiver.enable(manifest: makeClockManifest(schemaVersion: 1), storage: receiverStorage)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 0x4B61_0003))

        let refusedKey = UUID(), goodKey = UUID()
        let undecodable = batchPayload(
            recordJSON(schemaVersion: 2, rowKey: refusedKey, title: "Refused", atSeconds: "9007199254740993")
        )

        // Premise: with 2^53 in the same place the batch decodes, so the literal one
        // past 2^53 is the only thing that makes it undecodable.
        _ = try JSONDecoder().decode([SyncRecord].self, from: batchPayload(
            recordJSON(schemaVersion: 2, rowKey: refusedKey, title: "Refused", atSeconds: "9007199254740992")
        ))
        #expect(throws: DecodingError.self) {
            _ = try JSONDecoder().decode([SyncRecord].self, from: undecodable)
        }

        let receiverKey = await receiver.identity.publicKey
        let senderIdentity = await sender.identity
        try inject(undecodable, from: senderIdentity, to: receiverKey, through: relay, physicalTime: 6000)
        try inject(
            batchPayload(recordJSON(schemaVersion: 1, rowKey: goodKey, title: "Good row")),
            from: senderIdentity,
            to: receiverKey,
            through: relay,
            physicalTime: 6001
        )

        let receipt = try await receiver.pull()

        #expect(receipt.conflicts == 1,
                "the undecodable envelope must count as exactly one conflict, got \(receipt.conflicts)")
        #expect(receipt.pulled == 1,
                "the next envelope's record must still be applied, got pulled \(receipt.pulled)")

        let held = try await SkewReplay.countHeld(from: receiverStorage,
                                                  sideTable: FederationStateActor.fedPendingSkewTable)
        #expect(held == 0, "an undecodable envelope holds nothing, got \(held)")

        let items = try await receiverStorage.rowStore.query(table: "items", where: nil)
        #expect(items.count == 1, "items must hold only the good row, got \(items.count)")
        if let row = items.first, case .text(let title) = row["title"] {
            #expect(title == "Good row", "the applied row must be the good record")
        } else {
            Issue.record("the good row is missing from items")
        }

        try await sender.disable()
        try await receiver.disable()
    }

    /// One pull holds one future-schema record. The
    /// hold's received_at is the ISO8601 form of the receipt's timestamp, and the
    /// engine's lastPullAt is that same instant: the pull reads the clock once, at
    /// its start, and every stamp it writes comes from that one read.
    @Test("T5: one pull stamps its held row, its receipt and lastPullAt from one clock read")
    func pullStampsOneClockReadOnHoldReceiptAndLastPull() async throws {
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay)
        let receiver = FederationSyncEngine(relay: relay)
        let senderStorage = try await makeClockStorage()
        let receiverStorage = try await makeClockStorage()
        try await sender.enable(manifest: makeClockManifest(schemaVersion: 1), storage: senderStorage)
        try await receiver.enable(manifest: makeClockManifest(schemaVersion: 1), storage: receiverStorage)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 0x4B61_0005))

        let heldKey = UUID()
        try inject(
            batchPayload(recordJSON(schemaVersion: 2, rowKey: heldKey, title: "Held row")),
            from: await sender.identity,
            to: await receiver.identity.publicKey,
            through: relay,
            physicalTime: 6000
        )

        let receipt = try await receiver.pull()

        let rows = try await receiverStorage.rowStore.query(
            table: FederationStateActor.fedPendingSkewTable, where: nil
        )
        #expect(rows.count == 1, "the future-schema record must be held, got \(rows.count)")
        if let row = rows.first {
            if case .text(let receivedAt) = row["received_at"] {
                #expect(receivedAt == ISO8601DateFormatter().string(from: receipt.timestamp),
                        "received_at must be the receipt's instant, got \(receivedAt)")
            } else {
                Issue.record("received_at not found or wrong type")
            }
            if case .blob(let payload) = row["payload"],
               case .uuid(let storedID) = row["id"] {
                let decoded = try JSONDecoder().decode(SyncRecord.self, from: payload)
                #expect(storedID == PendingSkewQueue.entryID(for: decoded),
                        "the held row's id must be the entry id of the held record")
            } else {
                Issue.record("payload or id not found or wrong type")
            }
        }

        let lastPull = await receiver.stateActor.lastPullAt
        #expect(lastPull == receipt.timestamp,
                "lastPullAt must be the pull's own clock read, got \(String(describing: lastPull)) against receipt \(receipt.timestamp)")

        try await sender.disable()
        try await receiver.disable()
    }

    /// Inbound site (FederationSyncEngine.pull, the decode of each envelope's record
    /// array). The envelope carries a record whose `at` payload is 4503599627370497.5.
    /// The wire rule refuses that literal, so the whole envelope is one conflict and
    /// none of its records are applied. A float read would round the literal to
    /// 4503599627370498 and apply the row.
    @Test("inboundEnvelopeRefusesInexactTimestamp: an envelope with an inexact timestamp is one conflict and applies no row")
    func inboundEnvelopeRefusesInexactTimestamp() async throws {
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay)
        let receiver = FederationSyncEngine(relay: relay)
        let senderStorage = try await makeClockStorage()
        let receiverStorage = try await makeAtClockStorage()
        try await sender.enable(manifest: makeClockManifest(schemaVersion: 1), storage: senderStorage)
        try await receiver.enable(manifest: makeClockManifest(schemaVersion: 1), storage: receiverStorage)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 0x4B61_0006))

        let refusedKey = UUID()
        let receiverKey = await receiver.identity.publicKey
        let senderIdentity = await sender.identity
        try inject(
            batchPayload(recordJSON(schemaVersion: 1, rowKey: refusedKey, title: "Refused",
                                    atSeconds: "4503599627370497.5")),
            from: senderIdentity,
            to: receiverKey,
            through: relay,
            physicalTime: 6000
        )

        let receipt = try await receiver.pull()

        #expect(receipt.conflicts == 1,
                "the refused envelope must count as exactly one conflict, got \(receipt.conflicts)")
        #expect(receipt.pulled == 0,
                "no record of the refused envelope may be applied, got pulled \(receipt.pulled)")

        let items = try await receiverStorage.rowStore.query(table: "items", where: nil)
        #expect(items.isEmpty, "items must hold no row from the refused envelope, got \(items.count)")
        for row in items {
            if case .timestamp(let at) = row["at"] {
                #expect(at.timeIntervalSince1970 != 4503599627370498,
                        "no applied row may carry the rounded value 4503599627370498")
            }
        }

        try await sender.disable()
        try await receiver.disable()
    }
}

// MARK: - Helpers for the inbound refusal test

/// Open InMemoryStorage with an `items` table that has a timestamp column, so a row
/// carrying an `at` value is visible to the test.
private func makeAtClockStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
        TableDeclaration(name: "items", columns: [
            .uuid("id"),
            .text("title"),
            .timestamp("at", nullable: true),
        ], primaryKey: ["id"])
    ]))
    return storage
}
