import Foundation
import OSLog
import GeniusLocusKit
import LocusKit

/// Checks each recall's content query against an ordered script without opening
/// an estate, and records the instant each `recall(_:now:)` receives. All
/// mutable state lives inside the lock for safe task sharing.
final class FakeBranchHandle: BranchHandle {
    enum TestError: Error {
        case unexpectedCall(String)
    }

    let branchID: BranchID
    let name = "fake-branch"
    let status: BranchStatus = .active
    let lineageDepth = 1
    var disqualificationReason: String? { nil }
    var isDisqualified: Bool { disqualificationReason != nil }

    private struct State: Sendable {
        var recallResults: [(query: String, result: [Drawer])]
        var drawers: [Drawer]
        var captureCount = 0
        var recalledAt: [Date] = []
    }

    private let state: OSAllocatedUnfairLock<State>

    init(
        branchID: BranchID = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1)),
        drawers: [Drawer] = [],
        recallResults: [(query: String, result: [Drawer])] = []
    ) {
        self.branchID = branchID
        state = OSAllocatedUnfairLock(initialState: State(recallResults: recallResults, drawers: drawers))
    }

    var captureCount: Int { state.withLock { $0.captureCount } }
    var drawers: [Drawer] { state.withLock { $0.drawers } }
    var recalledAt: [Date] { state.withLock { $0.recalledAt } }

    func recall(_ frame: RecallFrame, now: Date) async throws -> [Drawer] {
        try state.withLock {
            $0.recalledAt.append(now)
            return try Self.nextScriptedResult(for: frame, in: &$0)
        }
    }

    /// Pops the next scripted result when the frame's content queries match it.
    private static func nextScriptedResult(for frame: RecallFrame, in state: inout State) throws -> [Drawer] {
        let receivedQueries = frame.filterChain.compactMap { filter -> String? in
            if case let .contentMatches(query) = filter { return query }
            return nil
        }
        guard let expected = state.recallResults.first else {
            throw TestError.unexpectedCall("recall: scripted results exhausted")
        }
        guard receivedQueries == [expected.query] else {
            throw TestError.unexpectedCall(
                "recall: expected query \(String(reflecting: expected.query)), received \(String(reflecting: receivedQueries))"
            )
        }
        return state.recallResults.removeFirst().result
    }

    func capture(_ frame: CaptureFrame, now: Date) async throws -> Drawer {
        state.withLock {
            $0.captureCount += 1
            let drawer = Drawer(
                id: "\(branchID.uuidString)-capture-\($0.captureCount)",
                content: frame.content,
                parentNodeId: frame.room,
                addedBy: frame.addedBy,
                filedAt: now,
                eventTime: frame.eventTime,
                embeddingModelID: frame.embeddingModelID,
                lineageID: frame.lineageID ?? branchID
            )
            $0.drawers.append(drawer)
            return drawer
        }
    }

    func discard(now: Date) async throws {
        throw TestError.unexpectedCall("discard(now:)")
    }

    func disqualify(reason: String) async throws {
        throw TestError.unexpectedCall("disqualify")
    }

    func compareToParent(over interval: DateInterval, now: Date) async throws -> DifferentialReport {
        throw TestError.unexpectedCall("compareToParent(over:now:)")
    }

    /// Drawer IDs and result order feed benchmark scoring; the remaining
    /// required fields are deterministic fixture values.
    static func drawer(id: String, content: String, now: Date) -> Drawer {
        Drawer(
            id: id,
            content: content,
            parentNodeId: "fake-room",
            addedBy: "fake-branch",
            filedAt: now,
            embeddingModelID: "test-model-v1",
            lineageID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0))
        )
    }
}
