import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

/// `captureBatch` writes its drawers in one transaction, so the observer's
/// session finishes once per batch, not once per row (LOCUSKIT_SPEC
/// source-mutation observer). Each `finish` is one recorded call carrying
/// the drawer ids the session observed.
@Suite("Source mutation batch", .scratchDirectory)
struct SourceMutationBatchTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    private func frame(_ content: String) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: "notes", latticeAnchor: .udc("0"),
                     addedBy: "test-agent", embeddingModelID: "test-embed-v1", wing: "batch")
    }

    /// Observer call log: the inserted drawer ids of each finished session.
    private final class Calls: @unchecked Sendable {
        private let lock = NSLock()
        private var calls: [[String]] = []
        func record(_ ids: [String]) { lock.withLock { calls.append(ids) } }
        var all: [[String]] { lock.withLock { calls } }
    }

    /// Collects the inserted or updated drawer ids it observes; `finish`
    /// records them as one call.
    private actor RecordingSession: DrawerSourceMutationSession {
        let calls: Calls
        private var ids: [String] = []
        init(calls: Calls) { self.calls = calls }
        func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws {
            if case .text(let id)? = after?["id"] { ids.append(id) }
        }
        func finish(rows: any RowStore, now: Date) async throws { calls.record(ids) }
    }

    private struct RecordingObserver: DrawerSourceMutationObserver {
        let calls: Calls
        func makeSession() -> any DrawerSourceMutationSession { RecordingSession(calls: calls) }
    }

    private func observedEstate() async throws -> (Estate, Calls) {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "owner"),
            now: now)
        let calls = Calls()
        let installed = await estate.installSourceMutationObserver(backing: storage,
            observer: RecordingObserver(calls: calls))
        #expect(installed)
        return (estate, calls)
    }

    @Test func captureBatchHandsTheObserverEveryDrawerInOneCall() async throws {
        let (estate, calls) = try await observedEstate()
        let drawers = try await estate.captureBatch((0..<250).map { frame("batch drawer \($0)") }, now: now)
        #expect(calls.all.count == 1, "one observer call for a 250-drawer batch")
        #expect(calls.all.first == drawers.map(\.id), "every drawer, in write order")
    }

    @Test func aSingleCaptureIsTheOneElementCase() async throws {
        let (estate, calls) = try await observedEstate()
        let drawer = try await estate.capture(frame("one drawer"), now: now)
        #expect(calls.all == [[drawer.id]])
    }
}
