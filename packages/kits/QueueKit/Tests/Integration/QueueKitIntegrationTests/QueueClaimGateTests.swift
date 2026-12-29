import Testing
import SubstrateTypes
@testable import QueueKit
import QueueKitSharedTestSupport

private let gatedStream = StreamID(rawValue: "encode")
private let submitted = ["j1", "j2", "j3"]

enum GateBackendKind: String, CaseIterable, Sendable {
    case persistenceKit, filesystem
}

enum GateDrainPath: String, CaseIterable, Sendable {
    case facadeAll, facadeStream, backendAll, backendStream

    func drain(_ kit: QueueKit) async throws -> [String] {
        let claimed: [(job: Job, sessionID: SessionID)]
        switch self {
        case .facadeAll: claimed = try await kit.drain(limit: 10)
        case .facadeStream: claimed = try await kit.drain(stream: gatedStream, limit: 10)
        case .backendAll: claimed = try await kit.backend.drainAvailable(limit: 10)
        case .backendStream: claimed = try await kit.backend.drainAvailable(stream: gatedStream, limit: 10)
        }
        return claimed.map { $0.job.id.rawValue }
    }
}

private func makeGatedKit(_ kind: GateBackendKind, gate: StandInClaimGate?) async throws -> QueueKit {
    let kit: QueueKit
    switch kind {
    case .persistenceKit:
        kit = QueueKit(backend: try await makeInMemoryPersistenceKitBackend(claimGate: gate))
    case .filesystem:
        kit = try QueueKit(root: try makeQueueRoot(), hlcGenerator: HLCGenerator(nodeID: 1), claimGate: gate)
    }
    try await kit.send(gateJob("j2", gatedStream, 200))
    try await kit.send(gateJob("j1", gatedStream, 100))
    try await kit.send(gateJob("j3", gatedStream, 300))
    return kit
}

private let gateMatrix: [(GateBackendKind, GateDrainPath)] = GateBackendKind.allCases.flatMap { kind in
    GateDrainPath.allCases.map { (kind, $0) }
}

@Suite("QueueClaimGate contract (QUEUEKIT_SPEC B-11)")
struct QueueClaimGateTests {

    @Test("no gate: the drain claims every pending job in submit order", arguments: gateMatrix)
    func noGateClaimsAsBefore(kind: GateBackendKind, path: GateDrainPath) async throws {
        let kit = try await makeGatedKit(kind, gate: nil)
        defer { removeRoot(of: kit) }
        #expect(try await path.drain(kit) == submitted)
        #expect(try await kit.backend.pendingCount() == 0)
    }

    @Test("closed gate claims nothing; reopened, the same jobs are claimed", arguments: gateMatrix)
    func closedThenOpenGate(kind: GateBackendKind, path: GateDrainPath) async throws {
        let gate = StandInClaimGate(open: false)
        let kit = try await makeGatedKit(kind, gate: gate)
        defer { removeRoot(of: kit) }

        #expect(try await path.drain(kit).isEmpty)
        #expect(try await kit.backend.pendingCount() == 3)
        #expect(try await kit.backend.inFlight().isEmpty)
        #expect(gate.asks == 1)

        gate.setOpen(true)
        #expect(try await path.drain(kit) == submitted)
        #expect(gate.asks == 2)
    }

    @Test("the claim gate retry interval is 200 ms")
    func gateRetryIntervalIsTwoHundredMilliseconds() {
        #expect(QueueClaim.gateRetryInterval == .milliseconds(200))
    }
}
