// PersistenceKitBackendUnreadableExtensionsTests.swift
//
// A stored job whose `extensions` text does not parse is refused with
// `QueueError.decodingFailed`; it is never handed out with an empty map
// (QUEUEKIT_SPEC I-6). The drain claims before it decodes, so such a job is
// already claimed when it is refused: the same serializable claim retires it
// to `status = "done"`, `signal_status = "blocked"` (matching the Filesystem
// backend's B-6 rule), and it is never handed out or re-run.

import Foundation
import Testing
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import QueueKit

/// The scenario both the InMemory cases here and the live PostgreSQL cases
/// (`PersistenceKitBackendPostgreSQLTests`) run, so the two backends are held
/// to one outcome.
enum UnreadableExtensionsScenario {

    static let stream = StreamID(rawValue: "unreadable-ext")

    static func job(_ n: Int64, stream: StreamID = stream) -> Job {
        Job(id: JobID(rawValue: "job-\(n)"), streamID: stream,
            submittedAt: HLC(physicalTime: 1_780_000_000_000 + n, logicalCount: 0, nodeID: 1),
            payload: Data("p\(n)".utf8), extensions: ["k": .string("v\(n)")])
    }

    static func idPredicate(_ id: JobID) -> StoragePredicate {
        .eq(Column(table: queueKitTableName, name: "id"), .text(id.rawValue))
    }

    /// Overwrite a stored job's extensions with text that is not JSON.
    static func corruptExtensions(of id: JobID, in storage: any Storage) async throws {
        let n = try await storage.rowStore.update(
            table: queueKitTableName, values: ["extensions": .text("{not json")],
            where: idPredicate(id))
        #expect(n == 1, "the fixture corrupts one row")
    }

    static func rawRow(_ id: JobID, in storage: any Storage) async throws -> StorageRow? {
        try await storage.rowStore.query(table: queueKitTableName, where: idPredicate(id)).first
    }

    /// A batch of one readable and one unreadable job: the drain hands out
    /// only the readable one, retires the unreadable one as done/blocked, and
    /// neither a second drain nor a crash-recovery reclaim brings it back.
    static func drainRetiresTheUnreadableJob(
        _ backend: PersistenceKitBackend, _ storage: any Storage,
        streamScoped: Bool, label: String
    ) async throws {
        let good = job(1), bad = job(2)
        try await backend.write(good)
        try await backend.write(bad)
        try await corruptExtensions(of: bad.id, in: storage)

        let drained = streamScoped
            ? try await backend.drainAvailable(stream: stream, limit: 100_000)
            : try await backend.drainAvailable(limit: 100_000)
        #expect(drained.map(\.job.id) == [good.id], "\(label): only the readable job is handed out")
        #expect(drained.first?.job.extensions == good.extensions, "\(label): extensions intact")

        let row = try #require(try await rawRow(bad.id, in: storage))
        #expect(row["status"] == .text("done"), "\(label): the refused job is retired")
        #expect(row["signal_status"] == .text(ObservationStatus.blocked.rawValue),
                "\(label): recorded as blocked")
        #expect(row["extensions"] == .text("{not json"), "\(label): the stored text is kept as it was")

        let again = streamScoped
            ? try await backend.drainAvailable(stream: stream, limit: 100_000)
            : try await backend.drainAvailable(limit: 100_000)
        #expect(again.isEmpty, "\(label): never handed out again")
        #expect(try await backend.reclaimInFlight(stream: stream) == 1,
                "\(label): only the readable job is still in flight to reclaim")
        let afterReclaim = try await backend.drainAvailable(stream: stream, limit: 100_000)
        #expect(afterReclaim.map(\.job.id) == [good.id], "\(label): the reclaim re-runs the readable job only")
        #expect(try await backend.inFlight().map(\.id) == [good.id], "\(label): inspection skips the refused job")
        print("\(label): drained \(drained.map(\.job.id.rawValue)), refused row status \(String(describing: row["status"])), signal \(String(describing: row["signal_status"]))")
    }
}

@Suite("PersistenceKitBackend refuses unreadable stored extensions (QUEUEKIT_SPEC I-6)")
struct PersistenceKitBackendUnreadableExtensionsTests {

    func makeBackend() async throws -> (PersistenceKitBackend, InMemoryStorage) {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: storage)
        return (PersistenceKitBackend(storage: storage), storage)
    }

    @Test func aStoredJobWithUnparseableExtensionsIsRefusedWithDecodingFailed() async throws {
        let (backend, storage) = try await makeBackend()
        let bad = UnreadableExtensionsScenario.job(7)
        try await backend.write(bad)
        try await UnreadableExtensionsScenario.corruptExtensions(of: bad.id, in: storage)
        let row = try #require(try await UnreadableExtensionsScenario.rawRow(bad.id, in: storage))
        do {
            let job = try PersistenceKitBackend.decodeRow(row)
            Issue.record("unreadable extensions must be refused, read \(job.extensions)")
        } catch QueueError.decodingFailed(let jobID, _) {
            #expect(jobID == bad.id)
        } catch {
            Issue.record("expected decodingFailed, got \(error)")
        }
    }

    @Test func extensionsThatAreJSONButNotAnObjectAreRefused() async throws {
        let (backend, storage) = try await makeBackend()
        let bad = UnreadableExtensionsScenario.job(8)
        try await backend.write(bad)
        _ = try await storage.rowStore.update(
            table: queueKitTableName, values: ["extensions": .text("[1,2]")],
            where: UnreadableExtensionsScenario.idPredicate(bad.id))
        let row = try #require(try await UnreadableExtensionsScenario.rawRow(bad.id, in: storage))
        #expect(throws: QueueError.self) { _ = try PersistenceKitBackend.decodeRow(row) }
    }

    @Test func readableExtensionsDecode() async throws {
        let (backend, storage) = try await makeBackend()
        let good = UnreadableExtensionsScenario.job(9)
        try await backend.write(good)
        let row = try #require(try await UnreadableExtensionsScenario.rawRow(good.id, in: storage))
        #expect(try PersistenceKitBackend.decodeRow(row) == good)
    }

    /// Stored text reads with the first of duplicate keys, and no value past
    /// coding path 100 counted from the stored object (QUEUEKIT_SPEC I-6).
    @Test func storedExtensionsTextReadsAsTheRowDecodeReadsIt() async throws {
        let (backend, storage) = try await makeBackend()
        func nest(_ n: Int) -> String {
            #"{"k":"# + String(repeating: "[", count: n) + String(repeating: "]", count: n) + "}"
        }
        let cases: [(Int64, String, Bool)] = [
            (10, #"{"k":1,"k":2}"#, true), (11, nest(100), true), (12, nest(101), false)]
        for (i, text, readable) in cases {
            let job = UnreadableExtensionsScenario.job(i)
            try await backend.write(job)
            _ = try await storage.rowStore.update(
                table: queueKitTableName, values: ["extensions": .text(text)],
                where: UnreadableExtensionsScenario.idPredicate(job.id))
            let row = try #require(try await UnreadableExtensionsScenario.rawRow(job.id, in: storage))
            let read = try? PersistenceKitBackend.decodeRow(row)
            #expect((read != nil) == readable, "stored extensions \(i)")
            if i == 10 { #expect(read?.extensions["k"] == .int(1)) }
        }
    }

    @Test func drainRetiresAClaimedJobWithUnreadableExtensions() async throws {
        let (backend, storage) = try await makeBackend()
        try await UnreadableExtensionsScenario.drainRetiresTheUnreadableJob(
            backend, storage, streamScoped: false, label: "inMemory drainAvailable")
    }

    /// A refused row whose stored id is not text (a row written around the
    /// backend) is retired like any other, guarded on the id value as stored:
    /// two drains both succeed, neither hands it out, and a reclaim finds
    /// nothing to re-run. (An empty id cannot be written through the store:
    /// the row-key derivation refuses an empty primary key.)
    @Test func aRefusedRowWithANonTextIDIsRetiredAndTheDrainGoesOn() async throws {
        let (backend, storage) = try await makeBackend()
        _ = try await storage.rowStore.insert(table: queueKitTableName, values: [
            "id": .int(7), "stream_id": .text(UnreadableExtensionsScenario.stream.rawValue),
            "physical_time": .int(1_780_000_000_000), "logical_count": .int(0), "node_id": .int(1),
            "priority": .int(50), "status": .text("new"), "payload": .blob(Data("p".utf8)),
            "extensions": .text("{}"),
        ])
        #expect(try await backend.drainAvailable(limit: 100_000).isEmpty)
        #expect(try await backend.drainAvailable(limit: 100_000).isEmpty, "the second drain succeeds too")
        let rows = try await storage.rowStore.query(
            table: queueKitTableName, where: .eq(Column(table: queueKitTableName, name: "id"), .int(7)))
        #expect(rows.first?["status"] == .text("done"))
        #expect(rows.first?["signal_status"] == .text(ObservationStatus.blocked.rawValue))
        #expect(try await backend.reclaimInFlight(stream: UnreadableExtensionsScenario.stream) == 0)
    }

    @Test func streamDrainRetiresAClaimedJobWithUnreadableExtensions() async throws {
        let (backend, storage) = try await makeBackend()
        try await UnreadableExtensionsScenario.drainRetiresTheUnreadableJob(
            backend, storage, streamScoped: true, label: "inMemory drainAvailable(stream:)")
    }
}
