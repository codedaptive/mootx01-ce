// Kept over 150 lines: the shared fakes and fixtures of the Integration folder's suites, kept together so every test file in the folder uses one setup.
import AriaMCPWire
import ServingLib
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

// Shared fixtures for this folder's suites: scripted daemon connections, estate
// lifecycle replies, tool-call callers and gateway transports.

actor ReadyConnectionFixture: CommunityDaemonConnecting {
    private let caller: any MootEstateCalling
    private let estateID: UUID

    init(caller: any MootEstateCalling, estateID: UUID) {
        self.caller = caller
        self.estateID = estateID
    }

    func connect() async -> CommunityDaemonConnection {
        let identity = EstateIdentity.daemon(estate: estateID, service: "com.mootx01.daemon")
        return CommunityDaemonConnection(state: .ready(identity), caller: caller)
    }
}

actor LifecycleFixture: CommunityEstateLifecycleServicing {
    private var states: [CommunityEstateLifecycleState]

    init(states: [CommunityEstateLifecycleState]) {
        self.states = states
    }

    private func next() -> CommunityEstateLifecycleState {
        states.isEmpty ? .blocked(reason: "fixture-exhausted") : states.removeFirst()
    }

    func inspect() async -> CommunityEstateLifecycleState { next() }
    func createEstate(named name: String) async -> CommunityEstateLifecycleState { next() }
    func openEstate(id: UUID) async -> CommunityEstateLifecycleState { next() }
    func beginMigration(planID: UUID) async -> CommunityEstateLifecycleState { next() }
    func recover(choiceID: String) async -> CommunityEstateLifecycleState { next() }
    func cancel(operationID: UUID) async -> CommunityEstateLifecycleState { next() }
}

/// Answers each tool call with its scripted structured reply.
actor FeatureCallerFixture: MootEstateCalling {
    nonisolated let serverName = "ARIA_MCP"
    nonisolated let estateIdentity = EstateIdentity.daemon(
        estate: UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!,
        service: "com.mootx01.daemon"
    )

    private let responses: [String: JSONValue]

    init(responses: [String: JSONValue]) {
        self.responses = responses
    }

    func call(method: String, params: JSONValue?) async -> GatewayCall {
        failure("unsupported-call")
    }

    func callToolFull(_ name: String, arguments: [String: JSONValue]) async -> GatewayCall {
        guard let response = responses[name] else { return failure("missing-fixture") }
        return GatewayCall(
            requestJSON: "{}",
            responseJSON: "{}",
            text: "",
            structured: response,
            isError: false
        )
    }

    func toolsList() async -> JSONValue { .object(["tools": .array([])]) }

    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse? { nil }

    private func failure(_ reason: String) -> GatewayCall {
        GatewayCall(
            requestJSON: "{}",
            responseJSON: "{}",
            text: reason,
            structured: nil,
            isError: true
        )
    }
}

actor CommunityRecallTransport: GatewayTransport {
    private var requests: [JSONRPCRequest] = []

    func send(_ request: JSONRPCRequest) async throws -> JSONRPCResponse? {
        requests.append(request)
        guard let id = request.id else { return nil }
        return .ok(id, .object([
            "content": .array([.object([
                "type": .string("text"),
                "text": .string("found 1 result"),
            ])]),
            "structuredContent": .object([
                "results": .array([.object([
                    "id": .string("11111111-2222-3333-4444-555555555555"),
                    "subject": .string("Quarterly planning is Thursday"),
                    "content": .string("The planning session moved to Thursday."),
                ])]),
            ]),
            "isError": .bool(false),
        ]))
    }

    func memorySearchRequest() -> JSONRPCRequest? {
        requests.last { request in
            request.method == "tools/call"
                && request.params?.objectValue?["name"]?.stringValue == "moot_memory_search"
        }
    }
}

let communityCompatibility: FirstPartyProviderCompatibility = {
    let contract = FirstPartyProviderClientContract.current
    return FirstPartyProviderCompatibility(
        contractVersion: contract.contractVersion,
        ariaSupportedVersion: contract.ariaSupportedVersion,
        capabilityDigest: contract.capabilityDigest
    )
}()

func communityCaller(
    transport: any GatewayTransport,
    estateID: UUID
) -> MootCaller {
    MootCaller(
        transport: transport,
        serverName: DaemonContract.serverName,
        estateIdentity: .daemon(
            estate: estateID,
            service: DaemonContract.serviceIdentifier
        ),
        firstPartyProviderCompatibility: communityCompatibility
    )
}

actor SequencedReadyConnectionFixture: CommunityDaemonConnecting {
    private var callers: [any MootEstateCalling]
    private let estateID: UUID
    private var count = 0

    init(callers: [any MootEstateCalling], estateID: UUID) {
        self.callers = callers
        self.estateID = estateID
    }

    func connect() async -> CommunityDaemonConnection {
        count += 1
        guard !callers.isEmpty else {
            return CommunityDaemonConnection(state: .unavailable)
        }
        return CommunityDaemonConnection(
            state: .ready(.daemon(
                estate: estateID,
                service: DaemonContract.serviceIdentifier
            )),
            caller: callers.removeFirst()
        )
    }

    func connectCount() -> Int { count }
}

actor RestartingCommunityTransport: GatewayTransport {
    static let capturedRecordID = UUID(
        uuidString: "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC"
    )!

    private let failingTool: String?
    private var requests: [JSONRPCRequest] = []

    init(failingTool: String? = nil) {
        self.failingTool = failingTool
    }

    func send(_ request: JSONRPCRequest) async throws -> JSONRPCResponse? {
        requests.append(request)
        guard let id = request.id else { return nil }
        let tool = request.params?.objectValue?["name"]?.stringValue
        if tool == failingTool {
            throw URLError(.cannotConnectToHost)
        }
        return .ok(id, Self.toolResult(tool))
    }

    func request(for tool: String) -> JSONRPCRequest? {
        requests.last {
            $0.method == "tools/call"
                && $0.params?.objectValue?["name"]?.stringValue == tool
        }
    }

    func requestCount(for tool: String) -> Int {
        requests.count {
            $0.method == "tools/call"
                && $0.params?.objectValue?["name"]?.stringValue == tool
        }
    }

    private static func toolResult(_ tool: String?) -> JSONValue {
        let structured: JSONValue
        switch tool {
        case "moot_community_capture_choices":
            structured = .object([
                "destinations": .array([.object([
                    "id": .string("inbox"),
                    "title": .string("Inbox"),
                    "detail": .string("Review later"),
                ])]),
                "sensitivities": .array([.string("normal")]),
                "defaultPolicy": .object([
                    "destinationID": .string("inbox"),
                    "sensitivity": .string("normal"),
                    "exportEligible": .bool(false),
                    "lanEligible": .bool(false),
                ]),
            ])
        case "moot_community_capture":
            structured = .object([
                "outcome": .string("applied"),
                "recordID": .string(capturedRecordID.uuidString),
                "effectivePolicy": .object([
                    "destination": .object([
                        "id": .string("inbox"),
                        "title": .string("Inbox"),
                        "detail": .string("Review later"),
                    ]),
                    "sensitivity": .string("normal"),
                    "exportEligible": .bool(false),
                    "lanEligible": .bool(false),
                ]),
            ])
        case "moot_memory_search":
            structured = .object([
                "results": .array([.object([
                    "id": .string("11111111-2222-3333-4444-555555555555"),
                    "subject": .string("Quarterly planning is Thursday"),
                    "content": .string("The planning session moved to Thursday."),
                ])]),
            ])
        default:
            structured = .object([:])
        }
        return .object([
            "content": .array([.object([
                "type": .string("text"),
                "text": .string("ok"),
            ])]),
            "structuredContent": structured,
            "isError": .bool(false),
        ])
    }
}
