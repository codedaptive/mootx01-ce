// Kept over 150 lines: the shared fakes and fixtures of the CommunityBoundaryTests suites, kept together so every test file in the folder uses one setup.
import AriaMCPWire
import ServingLib
import Foundation
@testable import MootCommunityGateway
@testable import MootCommunityUI
import Testing

// Shared fixtures for this folder's suites: scripted capture and estate-lifecycle
// services, hosted-estates and setup-window daemon fixtures, and the connector
// verifier. CommunityHostedEstatesRefreshTests has its own fixtures file beside this one.

actor CaptureFixture: CommunityCaptureServicing {
    private var suppliedChoices: Result<CommunityCaptureChoices, CommunityCaptureServiceError>
    private var suppliedOutcomes: [CommunityCaptureOutcome]
    private(set) var requests: [CommunityCaptureRequest] = []

    init(
        choices: Result<CommunityCaptureChoices, CommunityCaptureServiceError>,
        outcome: CommunityCaptureOutcome = .failed(reason: "not-configured")
    ) {
        suppliedChoices = choices
        suppliedOutcomes = [outcome]
    }

    init(
        choices: Result<CommunityCaptureChoices, CommunityCaptureServiceError>,
        outcomes: [CommunityCaptureOutcome]
    ) {
        suppliedChoices = choices
        suppliedOutcomes = outcomes
    }

    func choices() async -> Result<CommunityCaptureChoices, CommunityCaptureServiceError> {
        suppliedChoices
    }

    func setChoices(_ choices: Result<CommunityCaptureChoices, CommunityCaptureServiceError>) {
        suppliedChoices = choices
    }

    func capture(_ request: CommunityCaptureRequest) async -> CommunityCaptureOutcome {
        requests.append(request)
        guard !suppliedOutcomes.isEmpty else { return .failed(reason: "fixture-exhausted") }
        if suppliedOutcomes.count == 1 { return suppliedOutcomes[0] }
        return suppliedOutcomes.removeFirst()
    }
}

actor SetupFixture: CommunityEstateLifecycleServicing {
    private var states: [CommunityEstateLifecycleState]
    private(set) var recoveryCalls = 0
    private(set) var openedEstateIDs: [UUID] = []

    init(states: [CommunityEstateLifecycleState]) { self.states = states }

    private func next() -> CommunityEstateLifecycleState {
        states.isEmpty ? .blocked(reason: "fixture-exhausted") : states.removeFirst()
    }

    func inspect() async -> CommunityEstateLifecycleState { next() }
    func createEstate(named name: String) async -> CommunityEstateLifecycleState { next() }
    func openEstate(id: UUID) async -> CommunityEstateLifecycleState {
        openedEstateIDs.append(id)
        return next()
    }
    func beginMigration(planID: UUID) async -> CommunityEstateLifecycleState { next() }
    func recover(choiceID: String) async -> CommunityEstateLifecycleState {
        recoveryCalls += 1
        return next()
    }
    func cancel(operationID: UUID) async -> CommunityEstateLifecycleState { next() }
}

let hostedID = UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
let hostedIdentity = EstateIdentity.daemon(estate: hostedID, service: DaemonContract.serviceIdentifier)

func hostedFixture() -> JSONValue {
    .object(["hosted": .array(["z", "closed", "a"].map { id in
        .object(["estateUUID": .string(id), "estateName": .string("Estate \(id)"), "kind": .string("GLK"),
                 "backend": .string(id == "closed" ? "closed" : "InMemory"),
                 "mountState": .string(id == "closed" ? "closed" : "mounted"),
                 "dutyState": .string(id == "closed" ? "stopped" : "running")])
    })])
}

actor HostedConnector: CommunityDaemonConnecting {
    let caller: MootCaller
    init(caller: MootCaller) { self.caller = caller }
    func connect() async -> CommunityDaemonConnection { CommunityDaemonConnection(state: .ready(hostedIdentity), caller: caller) }
}

actor HostedTransport: GatewayTransport {
    let fail: Bool
    init(fail: Bool) { self.fail = fail }
    func send(_ request: JSONRPCRequest) async throws -> JSONRPCResponse? {
        guard let id = request.id else { return nil }
        if request.method == ServingProfile.mootx01.hostedEstatesMethod {
            return fail ? .failure(id, JSONRPCError(code: -32001, message: "Unavailable")) : .ok(id, hostedFixture())
        }
        if request.method == "tools/list" { return .ok(id, .object(["tools": .array([])])) }
        return .ok(id, .object(["content": .array([]), "isError": .bool(true)]))
    }
}

/// Reads the shipped Community strings table. The old-style .strings file parses with
/// PropertyListSerialization. The path resolves from this file the way the
/// localization-key guard resolves it: Tests/CommunityBoundaryTests -> Tests -> apps/Mootx01-App.
func communityStrings() throws -> [String: String] {
    let appRoot = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()   // Tests/CommunityBoundaryTests
        .deletingLastPathComponent()   // Tests
        .deletingLastPathComponent()   // apps/Mootx01-App
    let data = try Data(contentsOf: appRoot.appendingPathComponent("CommunityApp/en.lproj/Localizable.strings"))
    let plist = try PropertyListSerialization.propertyList(from: data, options: [], format: nil)
    return try #require(plist as? [String: String], "Localizable.strings did not parse as a string table")
}

actor HostedLifecycle: CommunityEstateLifecycleServicing {
    func inspect() async -> CommunityEstateLifecycleState {
        .ready(CommunityEstateReceipt(estate: CommunityEstateSummary(id: hostedID, name: "Home", schemaVersion: "1.1"), receiptID: UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!))
    }
    func createEstate(named name: String) async -> CommunityEstateLifecycleState { await inspect() }
    func openEstate(id: UUID) async -> CommunityEstateLifecycleState { await inspect() }
    func beginMigration(planID: UUID) async -> CommunityEstateLifecycleState { await inspect() }
    func recover(choiceID: String) async -> CommunityEstateLifecycleState { await inspect() }
    func cancel(operationID: UUID) async -> CommunityEstateLifecycleState { await inspect() }
}

let setupWindowEstateID = UUID(uuidString: "CCCCCCCC-CCCC-CCCC-CCCC-CCCCCCCCCCCC")!
let setupWindowIdentity = EstateIdentity.daemon(estate: setupWindowEstateID, service: DaemonContract.serviceIdentifier)

@MainActor
func makeSetupWindowModel(transport: SetupWindowTransport, matchingEstate: Bool = true) -> CommunityAppModel {
    let contract = FirstPartyProviderClientContract.current
    let caller = MootCaller(transport: transport, serverName: DaemonContract.serverName,
        estateIdentity: setupWindowIdentity,
        firstPartyProviderCompatibility: FirstPartyProviderCompatibility(contractVersion: contract.contractVersion, ariaSupportedVersion: contract.ariaSupportedVersion, capabilityDigest: contract.capabilityDigest))
    return CommunityAppModel(connector: SetupWindowConnector(caller: caller), setupService: SetupWindowLifecycle(matchingEstate: matchingEstate), captureService: UnavailableCommunityCaptureService(), reviewPort: FakeReviewPort(), obsidianPort: FakeObsidianPort(), transferPort: FakeTransferPort(), lanPort: FakeLANPort())
}

actor SetupWindowConnector: CommunityDaemonConnecting {
    let caller: MootCaller
    init(caller: MootCaller) { self.caller = caller }
    func connect() async -> CommunityDaemonConnection {
        CommunityDaemonConnection(state: .ready(setupWindowIdentity), caller: caller)
    }
}

actor SetupWindowLifecycle: CommunityEstateLifecycleServicing {
    let matchingEstate: Bool
    init(matchingEstate: Bool) { self.matchingEstate = matchingEstate }
    func inspect() async -> CommunityEstateLifecycleState {
        .ready(CommunityEstateReceipt(estate: CommunityEstateSummary(id: matchingEstate ? setupWindowEstateID : UUID(uuidString: "EEEEEEEE-EEEE-EEEE-EEEE-EEEEEEEEEEEE")!, name: "Home", schemaVersion: "1.1"), receiptID: UUID(uuidString: "DDDDDDDD-DDDD-DDDD-DDDD-DDDDDDDDDDDD")!))
    }
    func createEstate(named name: String) async -> CommunityEstateLifecycleState { await inspect() }
    func openEstate(id: UUID) async -> CommunityEstateLifecycleState { await inspect() }
    func beginMigration(planID: UUID) async -> CommunityEstateLifecycleState { await inspect() }
    func recover(choiceID: String) async -> CommunityEstateLifecycleState { await inspect() }
    func cancel(operationID: UUID) async -> CommunityEstateLifecycleState { await inspect() }
}

actor SetupWindowTransport: GatewayTransport {
    private(set) var setupRequests: [JSONRPCRequest] = []
    private let refuse: Bool
    private let holdFirst: Bool
    private var held = false
    private var heldWaiter: CheckedContinuation<Void, Never>?
    private var releaseWaiter: CheckedContinuation<Void, Never>?

    init(refuse: Bool = false, holdFirst: Bool = false) {
        self.refuse = refuse
        self.holdFirst = holdFirst
    }

    func waitUntilFirstHeld() async {
        if held { return }
        await withCheckedContinuation { heldWaiter = $0 }
    }

    func releaseFirst() {
        releaseWaiter?.resume()
        releaseWaiter = nil
    }

    func send(_ request: JSONRPCRequest) async throws -> JSONRPCResponse? {
        guard let id = request.id else { return nil }
        if request.method == "mootx01/manager/open-setup-window" {
            setupRequests.append(request)
            if refuse { return .failure(id, JSONRPCError(code: -32601, message: "Method not found")) }
            if holdFirst && setupRequests.count == 1 {
                held = true
                heldWaiter?.resume()
                heldWaiter = nil
                await withCheckedContinuation { releaseWaiter = $0 }
                return .ok(id, .object(["setup_code": .string("K7Q2-9XPM")]))
            }
            let code = holdFirst ? "NEW2-7QPM" : "K7Q2-9XPM"
            return .ok(id, .object(["setup_code": .string(code)]))
        }
        if request.method == ServingProfile.mootx01.hostedEstatesMethod {
            return .ok(id, .object(["hosted": .array([])]))
        }
        if request.method == "tools/list" { return .ok(id, .object(["tools": .array([])])) }
        return .ok(id, .object(["content": .array([]), "isError": .bool(true)]))
    }
}

final class SetupWindowLog: @unchecked Sendable {
    private let lock = NSLock()
    private var storage: [String] = []
    var lines: [String] { lock.withLock { storage } }
    func append(_ line: String) { lock.withLock { storage.append(line) } }
}

#if os(macOS)
actor ConnectorVerifier {
    struct Call: Sendable {
        let caller: any MootEstateCalling
        let descriptor: DaemonDescriptor
    }

    let verdict: CommunityContractIdentity.Verdict
    private(set) var calls: [Call] = []

    init(verdict: CommunityContractIdentity.Verdict) {
        self.verdict = verdict
    }

    func verify(caller: any MootEstateCalling, descriptor: DaemonDescriptor) -> CommunityContractIdentity.Verdict {
        calls.append(Call(caller: caller, descriptor: descriptor))
        return verdict
    }
}

actor ConnectorCaller: MootEstateCalling {
    nonisolated let serverName = "test-server"
    nonisolated let estateIdentity = EstateIdentity.ephemeral

    func call(method: String, params: JSONValue?) async -> GatewayCall {
        GatewayCall(requestJSON: "{}", responseJSON: "{}", text: "unsupported", structured: nil, isError: true)
    }

    func callToolFull(_ name: String, arguments: [String: JSONValue]) async -> GatewayCall {
        GatewayCall(requestJSON: "{}", responseJSON: "{}", text: "unsupported", structured: nil, isError: true)
    }

    func toolsList() async -> JSONValue { .object(["tools": .array([])]) }
    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse? { nil }
}
#endif
