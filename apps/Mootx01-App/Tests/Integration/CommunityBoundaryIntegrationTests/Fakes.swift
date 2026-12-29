// Kept over 150 lines: the one support file of this test folder, holding the fixtures and scripted
// callers every suite here uses.

import AriaMCPWire
import ServingLib
import Foundation
@testable import MootCommunityGateway
@testable import MootCommunityUI
import Testing

// The review ids the wire tests pass, copied from the unit target's Fakes.
enum Fakes {
    static let session1ID = UUID(uuidString: "AAAAAAAA-0001-4000-8000-000000000001")!
    static let action1ID = UUID(uuidString: "BBBBBBBB-0001-4000-8000-000000000001")!
    static let group1ID = UUID(uuidString: "EEEEEEEE-0001-4000-8000-000000000001")!
    static let choice1ID = UUID(uuidString: "FFFFFFFF-0001-4000-8000-000000000001")!
}

func communityLocalizationTable() throws -> [String: String] {
    let appRoot = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
    let data = try Data(contentsOf: appRoot.appendingPathComponent("CommunityApp/en.lproj/Localizable.strings"))
    let plist = try PropertyListSerialization.propertyList(from: data, options: [], format: nil)
    return try #require(plist as? [String: String], "Localizable.strings did not parse as a string table")
}

func frozenFixtureResult(family: String, caseID: String) throws -> JSONValue {
    var repositoryRoot = URL(fileURLWithPath: #filePath)
    for _ in 0..<6 { repositoryRoot.deleteLastPathComponent() }
    let fixtureURL = repositoryRoot
        .appendingPathComponent("apps/mootx01/Contracts/community-1.1/fixtures", isDirectory: true)
        .appendingPathComponent("\(family).json")
    let fixture = try #require(
        JSONSerialization.jsonObject(with: Data(contentsOf: fixtureURL)) as? [String: Any]
    )
    let cases = try #require(fixture["cases"] as? [[String: Any]])
    let selected = try #require(cases.first { $0["id"] as? String == caseID })
    return try JSONValue.from(try #require(selected["result"]))
}

/// Answers each tool call with its scripted structured reply; shared by the review wire tests in this target.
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

actor ContractIdentityCaller: MootEstateCalling {
    nonisolated let serverName = "ARIA_MCP"
    nonisolated let estateIdentity: EstateIdentity
    private let structured: JSONValue

    init(structured: JSONValue, estateID: UUID) {
        self.structured = structured
        estateIdentity = .daemon(estate: estateID, service: DaemonContract.serviceIdentifier)
    }

    func call(method: String, params: JSONValue?) async -> GatewayCall {
        failure("unsupported-call")
    }

    func callToolFull(_ name: String, arguments: [String: JSONValue]) async -> GatewayCall {
        guard name == CommunityContractIdentity.method, arguments.isEmpty else {
            return failure("unexpected-call")
        }
        return GatewayCall(
            requestJSON: "{}",
            responseJSON: "{}",
            text: "",
            structured: structured,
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

#if os(macOS)
enum BookmarkFlow: String, CaseIterable, Sendable {
    case importTransfer, exportTransfer, vault
}

struct BookmarkFlowResult {
    let options: [URL.BookmarkCreationOptions]
    let sent: [String]
    let expectedFolders: [URL]
}

func runBookmarkFlow(_ flow: BookmarkFlow, root: URL) async throws -> BookmarkFlowResult {
    let first = root.appendingPathComponent("first", isDirectory: true)
    let second = root.appendingPathComponent("second", isDirectory: true)
    try FileManager.default.createDirectory(at: first, withIntermediateDirectories: true)
    try FileManager.default.createDirectory(at: second, withIntermediateDirectories: true)
    let caller = BookmarkCaller()
    let box = CommunityFeatureCallerBox()
    await box.attach(caller)
    let recorder = BookmarkOptionsRecorder()
    let creator: CommunityBookmarkCreator = { url, options in
        recorder.record(options)
        return try defaultCommunityBookmarkCreator(url, options)
    }
    let tools: [String]
    let folders: [URL]
    switch flow {
    case .importTransfer:
        let port = DaemonTransferPort(
            callerBox: box, chooseImportSource: { first },
            chooseExportDestination: { nil }, makeBookmark: creator
        )
        _ = await port.selectImportSource()
        _ = await port.planImport(sourceURL: first)
        tools = ["moot_community_transfer_import_source", "moot_community_transfer_import_plan"]
        folders = [first, first]
    case .exportTransfer:
        let saveURL = first.appendingPathComponent("MOOTx01 Export")
        let port = DaemonTransferPort(
            callerBox: box, chooseImportSource: { nil },
            chooseExportDestination: { saveURL }, makeBookmark: creator
        )
        _ = await port.selectExportDestination()
        _ = await port.planExport(destinationURL: saveURL, scopeToken: "scope")
        tools = ["moot_community_transfer_export_destination", "moot_community_transfer_export_plan"]
        folders = [first, first]
    case .vault:
        let chooser = BookmarkVaultChooser(urls: [first, second])
        let port = DaemonObsidianSyncPort(
            callerBox: box, chooseVault: { await chooser.next() }, makeBookmark: creator
        )
        _ = await port.selectVault()
        _ = await port.selectVault()
        tools = ["moot_community_obsidian_select_vault"]
        folders = [first, second]
    }
    var sent: [String] = []
    for tool in tools {
        let arguments = await caller.arguments(for: tool)
        sent.append(contentsOf: arguments.compactMap { $0["bookmark"]?.stringValue })
    }
    return BookmarkFlowResult(options: recorder.snapshot(), sent: sent, expectedFolders: folders)
}

final class BookmarkOptionsRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [URL.BookmarkCreationOptions] = []

    func record(_ options: URL.BookmarkCreationOptions) {
        lock.withLock { values.append(options) }
    }

    func snapshot() -> [URL.BookmarkCreationOptions] {
        lock.withLock { values }
    }
}

actor BookmarkVaultChooser {
    private var urls: [URL]
    init(urls: [URL]) { self.urls = urls }
    func next() -> URL? { urls.isEmpty ? nil : urls.removeFirst() }
}

actor BookmarkCaller: MootEstateCalling {
    nonisolated let serverName = "ARIA_MCP"
    nonisolated let estateIdentity = EstateIdentity.daemon(
        estate: UUID(), service: "com.mootx01.daemon"
    )
    private var calls: [String: [[String: JSONValue]]] = [:]

    func arguments(for tool: String) -> [[String: JSONValue]] { calls[tool, default: []] }

    func call(method: String, params: JSONValue?) async -> GatewayCall {
        GatewayCall(requestJSON: "{}", responseJSON: "{}", text: "unsupported", structured: nil, isError: true)
    }

    func callToolFull(_ name: String, arguments: [String: JSONValue]) async -> GatewayCall {
        calls[name, default: []].append(arguments)
        let response: JSONValue
        switch name {
        case "moot_community_transfer_import_source":
            response = .object([
                "outcome": .string("selected"),
                "format": .object(["name": .string("test"), "recognized": .bool(true)]),
            ])
        case "moot_community_transfer_export_destination":
            response = .object(["outcome": .string("selected")])
        case "moot_community_obsidian_select_vault":
            response = .object([
                "outcome": .string("selected"), "vaultURL": .string("file:///vault"),
                "displayName": .string("vault"),
            ])
        default:
            response = .object([:])
        }
        return GatewayCall(requestJSON: "{}", responseJSON: "{}", text: "", structured: response, isError: false)
    }

    func toolsList() async -> JSONValue { .object(["tools": .array([])]) }
    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse? { nil }
}
#endif
