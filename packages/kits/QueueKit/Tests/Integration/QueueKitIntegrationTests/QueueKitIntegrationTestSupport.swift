import Foundation
import QueueKit
import QueueKitSharedTestSupport
import SubstrateTypes
import Testing

let streamA = StreamID(rawValue: "encode")
let streamB = StreamID(rawValue: "import")

/// One queue shape and the answer the contract gives for stream A.
enum FilesystemNewestCase: String, CaseIterable, Sendable {
    case emptyStream, newOnly, claimOnly, curOnly, bothMaxInNew, bothMaxInCur, otherStreamIgnored, doneIgnored

    var expected: HLC? {
        switch self {
        case .emptyStream: nil
        case .newOnly: stamp(300, 2, 1)
        case .claimOnly: stamp(700, 0, 1)
        case .curOnly: stamp(250, 1, 2)
        case .bothMaxInNew: stamp(400, 0, 1)
        case .bothMaxInCur: stamp(500, 3, 1)
        case .otherStreamIgnored: stamp(100, 0, 1)
        case .doneIgnored: stamp(100, 0, 1)
        }
    }

    func build(_ q: FilesystemBackend) async throws {
        switch self {
        case .emptyStream:
            try await q.write(job("b1", streamB, stamp(900, 0, 1)))
        case .newOnly:
            try await q.write(job("a1", streamA, stamp(300, 1, 1)))
            try await q.write(job("a2", streamA, stamp(300, 2, 1)))
            try await q.write(job("a3", streamA, stamp(200, 9, 1)))
        case .claimOnly:
            // A job between the two claim renames: new/X moved to claim/<token>-X.
            try await q.write(job("a1", streamA, stamp(700, 0, 1)))
            let fm = FileManager.default
            let name = try #require(try fm.contentsOfDirectory(atPath: q.root.appendingPathComponent("new").path).first)
            try fm.moveItem(
                at: q.root.appendingPathComponent("new/\(name)"),
                to: q.root.appendingPathComponent("claim/\(String(repeating: "a", count: 32))-\(name)"))
        case .curOnly:
            try await q.write(job("a1", streamA, stamp(250, 1, 1)))
            try await q.write(job("a2", streamA, stamp(250, 1, 2)))
            _ = try await q.drainAvailable(stream: streamA, limit: 100)
        case .bothMaxInNew:
            try await q.write(job("a1", streamA, stamp(100, 0, 1)))
            _ = try await q.drainAvailable(stream: streamA, limit: 100)
            try await q.write(job("a2", streamA, stamp(400, 0, 1)))
        case .bothMaxInCur:
            try await q.write(job("a1", streamA, stamp(500, 3, 1)))
            _ = try await q.drainAvailable(stream: streamA, limit: 100)
            try await q.write(job("a2", streamA, stamp(150, 0, 1)))
        case .otherStreamIgnored:
            try await q.write(job("b1", streamB, stamp(900, 0, 1)))
            _ = try await q.drainAvailable(stream: streamB, limit: 100)
            try await q.write(job("a1", streamA, stamp(100, 0, 1)))
            try await q.write(job("b2", streamB, stamp(950, 0, 1)))
        case .doneIgnored:
            try await q.write(job("a1", streamA, stamp(800, 0, 1)))
            _ = try await q.drainAvailable(stream: streamA, limit: 100)
            try await q.complete(JobID(rawValue: "a1"), status: .done, artifacts: [])
            try await q.write(job("a2", streamA, stamp(100, 0, 1)))
        }
    }
}

enum CurListingOperation: String, CaseIterable, Sendable {
    case complete, release, completeBatch, inFlight, reclaim
}

enum CurListingState: String, CaseIterable, Sendable {
    case missing, regularFile
}

enum CurListingOutcome: Equatable, Sendable {
    case jobNotFound(String)
    case completedCount(Int)
    case inFlightIDs([String])
    case backendUnavailable
    case otherError(String)
}

struct CurListingRow: Sendable, CustomTestStringConvertible {
    let operation: CurListingOperation
    let state: CurListingState
    let expected: CurListingOutcome
    var directory: String = "cur"
    var testDescription: String { "\(operation.rawValue) with \(directory)/ \(state.rawValue)" }
}
let curListingRows: [CurListingRow] = [
    CurListingRow(operation: .complete, state: .missing, expected: .jobNotFound("j1")),
    CurListingRow(operation: .release, state: .missing, expected: .jobNotFound("j1")),
    CurListingRow(operation: .completeBatch, state: .missing, expected: .completedCount(0)),
    CurListingRow(operation: .inFlight, state: .missing, expected: .inFlightIDs([])),
    CurListingRow(operation: .reclaim, state: .missing, expected: .completedCount(0)),
    CurListingRow(operation: .complete, state: .regularFile, expected: .backendUnavailable),
    CurListingRow(operation: .release, state: .regularFile, expected: .backendUnavailable),
    CurListingRow(operation: .completeBatch, state: .regularFile, expected: .backendUnavailable),
    CurListingRow(operation: .inFlight, state: .regularFile, expected: .backendUnavailable),
    CurListingRow(operation: .reclaim, state: .regularFile, expected: .backendUnavailable),
    CurListingRow(operation: .reclaim, state: .missing, expected: .completedCount(0), directory: "claim"),
    CurListingRow(operation: .reclaim, state: .regularFile, expected: .backendUnavailable, directory: "claim"),
]
func run(_ operation: CurListingOperation, on backend: FilesystemBackend) async -> CurListingOutcome {
    let id = JobID(rawValue: "j1")
    do {
        switch operation {
        case .complete:
            try await backend.complete(id, status: .done, artifacts: [])
            return .otherError("complete returned")
        case .release:
            try await backend.release(id, session: SessionID.mint())
            return .otherError("release returned")
        case .completeBatch:
            return .completedCount(try await backend.completeBatch([(jobID: id, status: .done)]))
        case .inFlight:
            return .inFlightIDs(try await backend.inFlight().map(\.id.rawValue))
        case .reclaim:
            return .completedCount(try await backend.reclaimInFlight())
        }
    } catch QueueError.jobNotFound(let missing) {
        return .jobNotFound(missing.rawValue)
    } catch QueueError.backendUnavailable {
        return .backendUnavailable
    } catch {
        return .otherError("\(error)")
    }
}
