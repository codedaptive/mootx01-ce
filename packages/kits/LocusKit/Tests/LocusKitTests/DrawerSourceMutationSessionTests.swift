import Foundation
import PersistenceKit
import Synchronization
import Testing
@testable import LocusKit

// The source-mutation observer opens one session per source transaction, reports
// each changed drawer row to it, and finishes it once on the transaction's own rows
// before commit; a throwing body skips `finish`.

private final class SessionLog: Sendable {
    let events = Mutex<[String]>([])
    let failOnObserve: Bool
    init(failOnObserve: Bool = false) { self.failOnObserve = failOnObserve }
    func append(_ event: String) { events.withLock { $0.append(event) } }
    var snapshot: [String] { events.withLock { $0 } }
}

private struct InjectedFailure: Error {}

private struct Recorder: DrawerSourceMutationObserver {
    let log: SessionLog
    func makeSession() -> any DrawerSourceMutationSession {
        log.append("session")
        return Session(log: log)
    }
    struct Session: DrawerSourceMutationSession {
        let log: SessionLog
        func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws {
            if log.failOnObserve { throw InjectedFailure() }
            log.append("observe \(before == nil ? "-" : "row") \(after == nil ? "-" : "row")")
        }
        func finish(rows: any RowStore, now: Date) async throws {
            // The transaction's own rows: the body's writes are visible here.
            log.append("finish \(try await rows.count(table: "drawers", where: nil))")
        }
    }
}

@Suite("Drawer source-mutation sessions", .scratchDirectory)
struct DrawerSourceMutationSessionTests {
    /// A fresh SQLite estate with the recorder installed, and its directory
    /// (removed by the test when it ends).
    private func makeEstate(_ log: SessionLog) async throws -> (Estate, URL) {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-source-session-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let storage = TestStorage.sqlite(dir.appendingPathComponent("estate.sqlite3"))
        let estate = try await Estate.create(storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "test-owner"), now: TestInstant.now)
        #expect(await estate.installSourceMutationObserver(backing: storage, observer: Recorder(log: log)))
        return (estate, dir)
    }

    private func frames(_ count: Int, lineages: [UUID]? = nil, prefix: String = "note") -> [CaptureFrame] {
        (0..<count).map { i in
            var frame = CaptureFrame(content: "\(prefix) \(i)", channel: .typed, room: "study",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "bilby", embeddingModelID: "minilm-v6",
                lineageID: lineages?[i])
            frame.wing = "w"
            return frame
        }
    }

    private func state(_ estate: Estate, _ id: String) async throws -> Int64 {
        let rows = try await estate.store.storage.rowStore.query(table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil)
        guard case .bitmap(let n)? = rows.first?["adjectiveBitmap"] else {
            if case .int(let n)? = rows.first?["adjectiveBitmap"] { return n & 0x3f }
            return -1
        }
        return n & 0x3f
    }

    /// A mixed batch on SQLite (fresh drawers and
    /// supersedes) is ONE session whose rows arrive in input order; a refused
    /// last drawer (secret + exportable, I-22) rolls every drawer, flip,
    /// tunnel and audit event of the batch back and never finishes.
    @Test func aMixedBatchIsOneInOrderSessionAndAllOrNothingOnSQLite() async throws {
        let log = SessionLog()
        let (estate, dir) = try await makeEstate(log)
        defer { try? FileManager.default.removeItem(at: dir) }
        let lineages = (0..<2).map { _ in UUID() }
        let seeds = try await estate.captureBatch(frames(2, lineages: lineages, prefix: "first"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let fresh = frames(2, prefix: "fresh")
        let revised = frames(2, lineages: lineages, prefix: "second")
        let before = log.snapshot.count
        let out = try await estate.captureBatch([fresh[0], revised[0], fresh[1], revised[1]], now: Date(timeIntervalSince1970: 1_700_000_000))
        // Per input drawer: a fresh insert, or a successor insert then the
        // predecessor's flip; one finish that sees all six rows.
        let fresh1 = ["observe - row"], supersede1 = ["observe - row", "observe row row"]
        #expect(Array(log.snapshot[before...]) == ["session"] + fresh1 + supersede1 + fresh1 + supersede1 + ["finish 6"])
        #expect(try await state(estate, seeds[0].id) == Int64(State.superseded.rawValue))
        #expect(try await state(estate, out[1].id) == Int64(State.active.rawValue))

        let rows = await estate.store.storage.rowStore
        func snapshot() async throws -> String {
            let drawers = try await rows.query(table: "drawers", where: nil, orderBy: [], limit: nil, offset: nil)
                .map { "\($0["id"].map { "\($0)" } ?? "")|\($0["adjectiveBitmap"].map { "\($0)" } ?? "")|"
                    + "\($0["tombstonedAt"].map { "\($0)" } ?? "nil")" }.sorted()
            return "\(drawers)|\(try await rows.count(table: "tunnels", where: nil))|"
                + "\(try await estate.store.storage.auditLog.count())"
        }
        let beforeRefusal = try await snapshot()
        var refused = frames(1, prefix: "refused")[0]
        refused.sensitivity = .secret
        refused.exportability = .public_
        let more = frames(2, lineages: [out[1].lineageID, out[3].lineageID], prefix: "third")
        let mark = log.snapshot.count
        await #expect(throws: (any Error).self) {
            _ = try await estate.captureBatch([frames(1, prefix: "fresh again")[0], more[0], more[1], refused], now: Date(timeIntervalSince1970: 1_700_000_000))
        }
        #expect(try await snapshot() == beforeRefusal, "nothing of the refused batch persists")
        // The session observed the batch's rows up to the refusal, then was
        // dropped without `finish`.
        let refusedEvents = Array(log.snapshot[mark...])
        #expect(refusedEvents.first == "session")
        #expect(!refusedEvents.contains { $0.hasPrefix("finish") }, "the refused batch never finishes its session")
    }

    /// A superseding re-import on SQLite is one session (successor, tunnel
    /// and flip rows of every drawer), every predecessor flips, and two frames
    /// of a new lineage leave one head.
    @Test func aSupersedingBatchIsOneSessionOnSQLite() async throws {
        let log = SessionLog()
        let (estate, dir) = try await makeEstate(log)
        defer { try? FileManager.default.removeItem(at: dir) }
        let lineages = (0..<3).map { _ in UUID() }
        let seeds = try await estate.captureBatch(frames(3, lineages: lineages, prefix: "first"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let before = log.snapshot.count
        let next = try await estate.captureBatch(frames(3, lineages: lineages, prefix: "second"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let sessionEvents = Array(log.snapshot[before...])
        // One session: per drawer the successor insert, then the
        // predecessor's state flip; one finish that sees all six rows.
        #expect(sessionEvents == ["session"] + Array(repeating: ["observe - row", "observe row row"], count: 3).flatMap { $0 }
            + ["finish 6"])
        let tunnels = Set(try await estate.store.storage.rowStore.query(table: "tunnels", where: nil,
            orderBy: [], limit: nil, offset: nil).compactMap { row -> String? in
                if case .text(let id)? = row["id"] { return id } else { return nil } })
        for (seed, successor) in zip(seeds, next) {
            #expect(try await state(estate, seed.id) == Int64(State.superseded.rawValue))
            #expect(try await state(estate, successor.id) == Int64(State.active.rawValue))
            #expect(tunnels.contains("supersedes:\(successor.id):\(seed.id)"))
        }
        let fresh = UUID()
        let pair = try await estate.captureBatch(frames(2, lineages: [fresh, fresh], prefix: "pair"), now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(try await state(estate, pair[0].id) == Int64(State.superseded.rawValue))
        #expect(try await state(estate, pair[1].id) == Int64(State.active.rawValue))
    }

    @Test func oneSessionSeesEveryRowThenFinishesOnceBeforeCommit() async throws {
        let log = SessionLog()
        let (estate, dir) = try await makeEstate(log)
        defer { try? FileManager.default.removeItem(at: dir) }
        _ = try await estate.captureBatch(frames(3), now: Date(timeIntervalSince1970: 1_700_000_000))
        // The batch is one source transaction: one session, three inserts,
        // one finish that already sees the three rows.
        #expect(log.snapshot == ["session", "observe - row", "observe - row", "observe - row", "finish 3"])
    }

    @Test func aThrowingBodySkipsFinishAndRollsBack() async throws {
        let log = SessionLog(failOnObserve: true)
        let (estate, dir) = try await makeEstate(log)
        defer { try? FileManager.default.removeItem(at: dir) }
        await #expect(throws: (any Error).self) { _ = try await estate.captureBatch(frames(3), now: Date(timeIntervalSince1970: 1_700_000_000)) }
        #expect(log.snapshot == ["session"])
        #expect(try await estate.store.storage.rowStore.count(table: "drawers", where: nil) == 0)
    }
}
