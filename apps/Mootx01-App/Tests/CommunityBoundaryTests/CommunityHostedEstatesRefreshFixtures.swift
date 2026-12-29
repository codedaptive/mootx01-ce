// Kept over 150 lines: the fakes and fixtures of the hosted-estates refresh tests, kept together so those tests use one setup.
import AriaMCPWire
import ServingLib
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

// Fixtures for CommunityHostedEstatesRefreshTests: a gate that holds a hosted-estates
// listing mid-flight, sequenced daemon connections and scripted gateway transports.

let refreshEstateID = UUID(uuidString: "CCCCCCCC-CCCC-CCCC-CCCC-CCCCCCCCCCCC")!
let refreshIdentity = EstateIdentity.daemon(estate: refreshEstateID, service: DaemonContract.serviceIdentifier)

func refreshFixture(_ ids: [String]) -> JSONValue {
    .object(["hosted": .array(ids.map { id in
        .object(["estateUUID": .string(id), "estateName": .string("Estate \(id)"), "kind": .string("GLK"),
                 "backend": .string("InMemory"), "mountState": .string("mounted"), "dutyState": .string("running")])
    })])
}

func refreshCaller(listing: [String], gate: RefreshGate?) -> MootCaller {
    refreshCaller(transport: GatedHostedTransport(listing: listing, gate: gate))
}

func refreshCaller(transport: any GatewayTransport) -> MootCaller {
    let contract = FirstPartyProviderClientContract.current
    return MootCaller(transport: transport, serverName: DaemonContract.serverName,
        estateIdentity: refreshIdentity,
        firstPartyProviderCompatibility: FirstPartyProviderCompatibility(contractVersion: contract.contractVersion, ariaSupportedVersion: contract.ariaSupportedVersion, capabilityDigest: contract.capabilityDigest))
}

/// Holds one suspension point until the test releases it, and lets the test wait until
/// something is held there. Only the test's wait is bounded: waitUntilHeld() throws
/// RefreshGateTimeout when no hold arrives within waitLimit, so the test fails instead of
/// hanging the run. hold() has no deadline; it parks until the test calls release().
actor RefreshGate {
    /// How long waitUntilHeld() waits for hold(). The hold itself resumes the waiter, so a
    /// green run returns as soon as the hold happens and the limit costs nothing there. The
    /// limit expires when the code under test has not reached hold() before it runs out,
    /// whether it never arrives or arrives late, and the test then fails rather than hangs.
    /// The path to the hold takes well under 0.1 s, but on 2026-10-28 a 2 s limit on this
    /// wait was exceeded under a loaded machine (8 concurrent xcodebuilds), so the limit
    /// leaves room for scheduling delay.
    static let waitLimit: Duration = .seconds(30)

    private var isHeld = false
    private var isReleased = false
    private var heldContinuation: CheckedContinuation<Void, Never>?
    private var holdWaiters: [Int: CheckedContinuation<Bool, Never>] = [:]
    private var nextWaiterID = 0

    func hold() async {
        isHeld = true
        for waiter in holdWaiters.values { waiter.resume(returning: true) }
        holdWaiters.removeAll()
        // A release that arrived before the hold passes straight through, so a gate the
        // test has already opened cannot strand a request.
        guard !isReleased else { return }
        await withCheckedContinuation { heldContinuation = $0 }
    }

    func waitUntilHeld() async throws {
        if isHeld { return }
        let id = nextWaiterID
        nextWaiterID += 1
        // The deadline is registered before this method suspends, so it cannot fire
        // before the waiter exists. It is cancelled as soon as the hold arrives.
        let deadline = Task {
            do { try await Task.sleep(for: Self.waitLimit) } catch { return }
            self.expireWaiter(id)
        }
        let held = await withCheckedContinuation { holdWaiters[id] = $0 }
        deadline.cancel()
        guard held else { throw RefreshGateTimeout() }
    }

    func release() {
        isReleased = true
        heldContinuation?.resume()
        heldContinuation = nil
    }

    private func expireWaiter(_ id: Int) {
        holdWaiters.removeValue(forKey: id)?.resume(returning: false)
    }
}

struct RefreshGateTimeout: Error, CustomStringConvertible {
    var description: String { "the RefreshGate was not reached within \(RefreshGate.waitLimit)" }
}

struct ConnectStep: Sendable {
    let caller: MootCaller
    var gate: RefreshGate?
}

/// Answers each connect() with the next step's ready caller, holding at that step's gate first.
actor SequencedConnector: CommunityDaemonConnecting {
    private var steps: [ConnectStep]
    init(steps: [ConnectStep]) { self.steps = steps }
    func connect() async -> CommunityDaemonConnection {
        let step = steps.removeFirst()
        if let gate = step.gate { await gate.hold() }
        return CommunityDaemonConnection(state: .ready(refreshIdentity), caller: step.caller)
    }
}

/// Answers the hosted-estates method with a fixed listing, held at the gate when one is set.
actor GatedHostedTransport: GatewayTransport {
    let listing: [String]
    let gate: RefreshGate?
    init(listing: [String], gate: RefreshGate?) {
        self.listing = listing
        self.gate = gate
    }
    func send(_ request: JSONRPCRequest) async throws -> JSONRPCResponse? {
        guard let id = request.id else { return nil }
        if request.method == ServingProfile.mootx01.hostedEstatesMethod {
            if let gate { await gate.hold() }
            return .ok(id, refreshFixture(listing))
        }
        if request.method == "tools/list" { return .ok(id, .object(["tools": .array([])])) }
        return .ok(id, .object(["content": .array([]), "isError": .bool(true)]))
    }
}

/// Answers hosted-estates requests in arrival order. The request armed with
/// holdNextHostedEstatesRequest(at:) is held at its gate and answered with heldListing
/// once the gate is released. Every other hosted-estates request is answered at once
/// with laterListing. Arming happens after start(), because start() reads the listing
/// itself and that read must not be the held one.
actor OverlappingHostedTransport: GatewayTransport {
    let heldListing: [String]
    let laterListing: [String]
    private var armedGate: RefreshGate?

    init(heldListing: [String], laterListing: [String]) {
        self.heldListing = heldListing
        self.laterListing = laterListing
    }

    func holdNextHostedEstatesRequest(at gate: RefreshGate) {
        armedGate = gate
    }

    func send(_ request: JSONRPCRequest) async throws -> JSONRPCResponse? {
        guard let id = request.id else { return nil }
        if request.method == ServingProfile.mootx01.hostedEstatesMethod {
            if let gate = armedGate {
                armedGate = nil
                await gate.hold()
                return .ok(id, refreshFixture(heldListing))
            }
            return .ok(id, refreshFixture(laterListing))
        }
        if request.method == "tools/list" { return .ok(id, .object(["tools": .array([])])) }
        return .ok(id, .object(["content": .array([]), "isError": .bool(true)]))
    }
}

actor RefreshLifecycle: CommunityEstateLifecycleServicing {
    func inspect() async -> CommunityEstateLifecycleState {
        .ready(CommunityEstateReceipt(estate: CommunityEstateSummary(id: refreshEstateID, name: "Home", schemaVersion: "1.1"), receiptID: UUID(uuidString: "DDDDDDDD-DDDD-DDDD-DDDD-DDDDDDDDDDDD")!))
    }
    func createEstate(named name: String) async -> CommunityEstateLifecycleState { await inspect() }
    func openEstate(id: UUID) async -> CommunityEstateLifecycleState { await inspect() }
    func beginMigration(planID: UUID) async -> CommunityEstateLifecycleState { await inspect() }
    func recover(choiceID: String) async -> CommunityEstateLifecycleState { await inspect() }
    func cancel(operationID: UUID) async -> CommunityEstateLifecycleState { await inspect() }
}
