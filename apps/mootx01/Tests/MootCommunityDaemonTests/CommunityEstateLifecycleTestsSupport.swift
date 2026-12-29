// CommunityEstateLifecycleTestsSupport.swift
// Shared setup for the CommunityEstateLifecycleTests families: scratch layout, dispatcher, call and shape helpers.
// Past 150 lines because it is the one setup file these four test files share (small-files rule 4).

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import ServingLib

// MARK: - Test infrastructure

/// Per-test scratch directory for the coordinator layout.
struct LifecycleScratch {
    let url: URL

    init() throws {
        url = FileManager.default.temporaryDirectory
            .appendingPathComponent("a3-lifecycle-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(
            at: url, withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
    }

    /// The layout URL passed to CommunityEstateLifecycleCoordinator.
    var layoutURL: URL { url }

    func remove() { try? FileManager.default.removeItem(at: url) }
}

/// Coordinator behavior uses the dispatcher's internal verified-request seam.
/// The real challenge/establish/MAC route is covered by the contract harness.
func lifecycleAuthenticatedDispatcher(
    info: ARIA_MCPDispatcher.ServerInfo,
    handler: any CommunityToolHandler
) -> ARIA_MCPDispatcher {
    ARIA_MCPDispatcher(info: info, communityHandler: handler)
        .withVerifiedFirstPartyRequest(
            FirstPartyAuthenticatedRequest(
                sessionIdentifier: Array(repeating: 0xA3, count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
                sequence: 1,
                body: Data(),
                restrictsRecallToExportable: false
            ),
            identity: FirstPartyServerIdentity(
                name: "mootx01-community-test",
                binaryVersion: "1.1.0",
                instanceIdentifier: UUID(uuidString: "A3000000-0000-0000-0000-000000000001")!,
                estateIdentifier: UUID(uuidString: "A3000000-0000-0000-0000-000000000002")!,
                descriptorGeneration: 1,
                credentialGeneration: 1,
                contractRevision: 1,
                mcpProtocolVersion: "2025-03-26"
            )
        )
}


/// Build a dispatcher with a live coordinator over `layoutURL`.
func makeLifecycleDispatcher(layoutURL: URL) -> (
    dispatcher: ARIA_MCPDispatcher,
    coordinator: CommunityEstateLifecycleCoordinator
) {
    // A transient record over the scratch directory: plaintext, identity in
    // memory, never written to any catalog file.
    let host = CommunityEstateHost(
        record: EstateRecord(name: layoutURL.lastPathComponent, directory: layoutURL, kind: .transient),
        kit: GeniusLocusKit(), ownerIdentifier: "com.mootx01.daemon.test")
    let coord = CommunityEstateLifecycleCoordinator(host: host, layoutURL: layoutURL)
    let providerState = CommunityProviderState(
        instanceIdentifier: UUID(uuidString: "A3000000-0000-0000-0000-000000000001")!,
        estateIdentifier: UUID()  // placeholder — estate endpoints derive from coordinator
    )
    let handler = CommunityContractDispatch(state: providerState, lifecycle: coord)
    let info = ARIA_MCPDispatcher.ServerInfo(name: "mootx01", version: "1.1.0")
    return (lifecycleAuthenticatedDispatcher(info: info, handler: handler), coord)
}

/// Execute a tool call and return the JSONRPCError if it returned an error payload.
func callToolExpectingError(
    _ dispatcher: ARIA_MCPDispatcher,
    name: String,
    arguments: JSONValue = .object([:])
) async -> JSONRPCError? {
    let req = JSONRPCRequest(
        id: .integer(1),
        method: "tools/call",
        params: .object(["name": .string(name), "arguments": arguments])
    )
    let resp = await dispatcher.handle(req)
    guard let r = resp, case .error(let err) = r.payload else { return nil }
    return err
}

/// Extracts the "state" string from a structuredContent dict.
func stateString(_ sc: [String: JSONValue]?) -> String? {
    guard let sc, case .string(let s) = sc["state"] else { return nil }
    return s
}

// MARK: - Contract shape validator
//
// Validates that a structuredContent dict matches the EstateLifecycleState
// discriminated-union shape from apps/mootx01/Contracts/community-1.1/contract.json.
// Scoped to the estate-family tools only.

/// Root URL of the repository (relative to this file).
var lifecycleRepoRoot: URL {
    URL(filePath: #filePath)
        .deletingLastPathComponent()  // CommunityEstateLifecycleTestsSupport.swift → MootCommunityDaemonTests/
        .deletingLastPathComponent()  // MootCommunityDaemonTests/ → Tests/
        .deletingLastPathComponent()  // Tests/ → apps/mootx01/
        .deletingLastPathComponent()  // apps/mootx01/ → apps/
        .deletingLastPathComponent()  // apps/ → repo root
}

/// The apps/mootx01/Contracts/community-1.1 directory.
var lifecycleContractRoot: URL {
    lifecycleRepoRoot.appendingPathComponent("apps/mootx01/Contracts/community-1.1")
}

/// Known EstateLifecycleState variants and their required extra keys.
/// Derived from apps/mootx01/Contracts/community-1.1/contract.json — kept in sync by
/// the endpoint-shape test, which parses the live contract file.
let estateLifecycleVariantRequiredKeys: [String: Set<String>] = [
    "checking":          [],
    "needsCreation":     [],
    "chooseExisting":    ["estates"],
    "missingKey":        ["estate", "choices"],
    "corrupt":           ["estate", "diagnosis", "choices"],
    "incompatible":      ["estate", "reason"],
    "migrationRequired": ["plan"],
    "migrating":         ["progress"],
    "ready":             ["receipt"],
    "cancelled":         ["resumable"],
    "blocked":           ["reason"],
]

/// Assert that `sc` is a valid EstateLifecycleState: has a known "state"
/// discriminator and all required keys for that variant.
func assertValidEstateLifecycleShape(
    _ sc: [String: JSONValue]?,
    context: String = ""
) {
    guard let sc else {
        Issue.record("assertValidEstateLifecycleShape: nil structuredContent\(context.isEmpty ? "" : " (\(context))")")
        return
    }
    guard case .string(let stateStr) = sc["state"] else {
        Issue.record("assertValidEstateLifecycleShape: missing 'state' key\(context.isEmpty ? "" : " (\(context))")")
        return
    }
    guard let required = estateLifecycleVariantRequiredKeys[stateStr] else {
        Issue.record("assertValidEstateLifecycleShape: unknown state '\(stateStr)'\(context.isEmpty ? "" : " (\(context))")")
        return
    }
    for key in required {
        if sc[key] == nil {
            Issue.record("assertValidEstateLifecycleShape: variant '\(stateStr)' missing required key '\(key)'\(context.isEmpty ? "" : " (\(context))")")
        }
    }
}
