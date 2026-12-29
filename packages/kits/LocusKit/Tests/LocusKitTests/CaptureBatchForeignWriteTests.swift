import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

// STORAGE-TX-WRITE-GATE at the capture-batch level, on SQLite. Task A runs a
// capture batch whose transaction is held open in the source-mutation
// session's `finish` (inside the transaction, before commit). While it is
// open, task B adds a tunnel and folds a coverage bit into a container
// fingerprint (`orIn`) through the same estate and storage. B's writes must
// not join A's transaction: they survive whether A rolls back or commits.
// Without the gate, B's writes could run inside A's transaction, so a
// rolled-back batch would take B's coverage bit with it, leaving the
// container's OR fingerprint missing a bit (the unsafe direction).

/// One-shot signal with untimed and bounded waits, plus an `isFired` state read.
private actor Signal {
    private var fired = false
    private var waiters: [CheckedContinuation<Void, Never>] = []
    private var timedWaiters: [UUID: CheckedContinuation<Bool, Never>] = [:]
    func fire() {
        fired = true
        for waiter in waiters { waiter.resume() }
        waiters.removeAll()
        for waiter in timedWaiters.values { waiter.resume(returning: true) }
        timedWaiters.removeAll()
    }
    func wait() async {
        if fired { return }
        await withCheckedContinuation { waiters.append($0) }
    }
    func wait(timeout: Duration) async -> Bool {
        if fired { return true }
        let key = UUID()
        return await withCheckedContinuation { continuation in
            timedWaiters[key] = continuation
            Task {
                try? await Task.sleep(for: timeout)
                self.expire(key)
            }
        }
    }
    private func expire(_ key: UUID) {
        timedWaiters.removeValue(forKey: key)?.resume(returning: false)
    }
    var isFired: Bool { fired }
}

private struct InjectedFailure: Error {}

/// Holds the batch transaction open in `finish` for up to 1.5 s awaiting B's
/// done event. Completion during that window marks the writes as joined; expiry
/// alone does not prove where B is waiting. Then fails or commits the batch.
private struct HoldingObserver: DrawerSourceMutationObserver {
    let opened: Signal
    let foreignDone: Signal
    let joined: Signal
    let fail: Bool
    func makeSession() -> any DrawerSourceMutationSession {
        Session(opened: opened, foreignDone: foreignDone, joined: joined, fail: fail)
    }
    struct Session: DrawerSourceMutationSession {
        let opened: Signal
        let foreignDone: Signal
        let joined: Signal
        let fail: Bool
        func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws {}
        func finish(rows: any RowStore, now: Date) async throws {
            await opened.fire()
            if await foreignDone.wait(timeout: .milliseconds(1_500)) { await joined.fire() }
            if fail { throw InjectedFailure() }
        }
    }
}

@Suite("Capture batch foreign writes", .scratchDirectory)
struct CaptureBatchForeignWriteTests {
    private func frames(_ count: Int) -> [CaptureFrame] {
        (0..<count).map { i in
            var frame = CaptureFrame(content: "batch note \(i)", channel: .typed, room: "study",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "bilby", embeddingModelID: "minilm-v6",
                lineageID: nil)
            frame.wing = "w"
            return frame
        }
    }

    @Test("a tunnel and a coverage bit written by another task during a capture batch never join it",
          arguments: [true, false])
    func foreignWritesNeverJoinTheBatch(batchFails: Bool) async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-batch-foreign-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let storage = TestStorage.sqlite(dir.appendingPathComponent("estate.sqlite3"))
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "test-owner"),
                                             now: TestInstant.now)
        let opened = Signal(), foreignDone = Signal(), joined = Signal()
        #expect(await estate.installSourceMutationObserver(backing: storage, observer: HoldingObserver(
            opened: opened, foreignDone: foreignDone, joined: joined, fail: batchFails)))

        let batch = Task { try await estate.captureBatch(frames(3), now: Date(timeIntervalSince1970: 1_700_000_000)) }
        await opened.wait()
        let tunnel = Tunnel(id: "foreign-tunnel", sourceWing: "other", sourceRoom: "a",
            targetWing: "other", targetRoom: "b", label: "references", addedBy: "bilby",
            filedAt: Date(timeIntervalSince1970: 1_700_000_000))
        let coverageBit: Int64 = 1 << 5
        let b = Task {
            try await estate.addTunnel(tunnel)
            try await estate.containerFP.orIn(wing: "other", room: "a",
                adjective: coverageBit, operational: 0, provenance: 0, now: TestInstant.now)
            await foreignDone.fire()
        }
        if batchFails {
            await #expect(throws: InjectedFailure.self) { _ = try await batch.value }
        } else {
            #expect(try await batch.value.count == 3)
        }
        try await b.value

        #expect(!(await joined.isFired), "B's writes completed inside A's open batch transaction: they joined it")
        let drawers = try await storage.rowStore.count(table: "drawers", where: nil)
        #expect(drawers == (batchFails ? 0 : 3), "A's drawers follow A's own outcome")
        #expect(try await estate.store.getTunnel(id: "foreign-tunnel") != nil, "B's tunnel must persist")
        let fingerprint = try await estate.containerFP.get(wing: "other", room: "a")
        #expect((fingerprint?.adjective ?? 0) & coverageBit != 0, "B's coverage bit must persist")
    }
}
