import Foundation
import SubstrateTypes
import QueueKitSharedTestSupport
@testable import QueueKit

enum NewestFixture {
    static let streamA = StreamID(rawValue: "encode")
    static let streamB = StreamID(rawValue: "import")
}

enum NewestCase: String, CaseIterable, Sendable {
    case emptyStream, newOnly, curOnly, bothMaxInNew, bothMaxInCur, otherStreamIgnored, doneIgnored
    case nodeIDSignedTie

    var expected: HLC? {
        switch self {
        case .emptyStream: return nil
        case .newOnly: return stamp(300, 2, 1)
        case .curOnly: return stamp(250, 1, 2)
        case .bothMaxInNew: return stamp(400, 0, 1)
        case .bothMaxInCur: return stamp(500, 3, 1)
        case .otherStreamIgnored, .doneIgnored: return stamp(100, 0, 1)
        case .nodeIDSignedTie: return stamp(600, 4, 1)
        }
    }

    func build(_ q: any QueueBackend) async throws {
        typealias F = NewestFixture
        let a = F.streamA, b = F.streamB
        switch self {
        case .emptyStream:
            try await q.write(job("b1", b, stamp(900, 0, 1)))
        case .newOnly:
            try await q.write(job("a1", a, stamp(300, 1, 1)))
            try await q.write(job("a2", a, stamp(300, 2, 1)))
            try await q.write(job("a3", a, stamp(200, 9, 1)))
        case .curOnly:
            try await q.write(job("a1", a, stamp(250, 1, 1)))
            try await q.write(job("a2", a, stamp(250, 1, 2)))
            _ = try await q.drainAvailable(stream: a, limit: 100)
        case .bothMaxInNew:
            try await q.write(job("a1", a, stamp(100, 0, 1)))
            _ = try await q.drainAvailable(stream: a, limit: 100)
            try await q.write(job("a2", a, stamp(400, 0, 1)))
        case .bothMaxInCur:
            try await q.write(job("a1", a, stamp(500, 3, 1)))
            _ = try await q.drainAvailable(stream: a, limit: 100)
            try await q.write(job("a2", a, stamp(150, 0, 1)))
        case .otherStreamIgnored:
            try await q.write(job("b1", b, stamp(900, 0, 1)))
            _ = try await q.drainAvailable(stream: b, limit: 100)
            try await q.write(job("a1", a, stamp(100, 0, 1)))
            try await q.write(job("b2", b, stamp(950, 0, 1)))
        case .doneIgnored:
            try await q.write(job("a1", a, stamp(800, 0, 1)))
            _ = try await q.drainAvailable(stream: a, limit: 100)
            try await q.complete(JobID(rawValue: "a1"), status: .done, artifacts: [])
            try await q.write(job("a2", a, stamp(100, 0, 1)))
        case .nodeIDSignedTie:
            try await q.write(job("a1", a, stamp(600, 4, -1)))
            try await q.write(job("a2", a, stamp(600, 4, 1)))
        }
    }
}

/// Implements only the requirements that have no default, so a call reaches
/// the protocol's default bodies.
struct BareBackend: QueueBackend {
    func write(_ job: Job) async throws {}
    func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] { [] }
    func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] { [] }
    func pendingCount() async throws -> Int { 0 }
    func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {}
    func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {}
    func inFlight() async throws -> [Job] { [] }
    func completed(streamID: StreamID?) async throws -> [Job] { [] }
}
