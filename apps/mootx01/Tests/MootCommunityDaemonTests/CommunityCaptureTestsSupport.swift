// CommunityCaptureTestsSupport.swift
//
// Shared setup for the capture endpoint tests in the CommunityCaptureTests*.swift files:
// the scratch estate, room seeding, the dispatcher builders, the error-path tool call,
// the empty-estate builder and the drawer counter.
// Longer than 150 lines: these seven helpers are the one setup the eight capture test
// files share, and they read as one unit.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import ServingLib

/// Per-test scratch directory with a seeded estate.
///
/// Seeds two rooms (personal/capture and work/inbox) using LocusKit's
/// `Estate.capture` (which creates wing and room nodes on demand). This
/// gives the capture coordinator real destinations to enumerate.
struct CaptureScratch {
    let url: URL

    /// The layout directory (= url). CommunityEstateLifecycleCoordinator
    /// and CommunityCaptureCoordinator use the layout directory convention
    /// (estate.sqlite at layoutURL/estate.sqlite).
    var layoutURL: URL { url }
    var estateURL: URL { url.appendingPathComponent("estate.sqlite") }

    init() throws {
        url = FileManager.default.temporaryDirectory
            .appendingPathComponent("a4-capture-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(
            at: url, withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
    }

    func remove() { try? FileManager.default.removeItem(at: url) }
}

/// Coordinator behavior uses the dispatcher's internal verified-request seam.
/// The real challenge/establish/MAC route is covered by the contract harness,
/// so this test target never creates a public Community route.
func captureAuthenticatedDispatcher(
    info: ARIA_MCPDispatcher.ServerInfo,
    handler: any CommunityToolHandler
) -> ARIA_MCPDispatcher {
    ARIA_MCPDispatcher(info: info, communityHandler: handler)
        .withVerifiedFirstPartyRequest(
            FirstPartyAuthenticatedRequest(
                sessionIdentifier: Array(repeating: 0xA4, count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
                sequence: 1,
                body: Data(),
                restrictsRecallToExportable: false
            ),
            identity: FirstPartyServerIdentity(
                name: "mootx01-community-test",
                binaryVersion: "1.1.0",
                instanceIdentifier: UUID(uuidString: "A4000000-0000-0000-0000-000000000001")!,
                estateIdentifier: UUID(uuidString: "A4000000-0000-0000-0000-000000000002")!,
                descriptorGeneration: 1,
                credentialGeneration: 1,
                contractRevision: 1,
                mcpProtocolVersion: "2025-03-26"
            )
        )
}

/// Seed a fresh estate at `estateURL` with two rooms:
///   - wing "personal", room "capture"
///   - wing "work",     room "inbox"
///
/// Returns after stamping and closing the estate so the capture coordinator can open it.
func seedEstateRooms(at estateURL: URL) async throws {
    let config = EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: estateURL, busyTimeout: 5.0)
    )
    let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: estateURL))
    let storage = try SQLiteStorage(configuration: config)
    let owner = OwnerCredentials(ownerIdentifier: "capture-test-seeder")
    let estate = try await Estate.open(
        storage: storage,
        owner: owner,
        identityKeyStore: InMemoryEstateIdentityKeyStore(),
        now: testNow
    )
    // Capture a seed drawer in each room. This is the only way to create
    // wing/room nodes via the public Estate API (node creation is implicit
    // in the capture path — see EstateVerbs.captureBatch's createNode calls).
    _ = try await estate.capture(CaptureFrame(
        content: "seed: personal capture room",
        channel: .typed,
        room: "capture",
        latticeAnchor: .udc("001"),
        addedBy: "test-seeder",
        embeddingModelID: "test-model-v1",
        wing: "personal"
    ), now: Date(timeIntervalSince1970: 1_700_000_000))
    _ = try await estate.capture(CaptureFrame(
        content: "seed: work inbox room",
        channel: .typed,
        room: "inbox",
        latticeAnchor: .udc("001"),
        addedBy: "test-seeder",
        embeddingModelID: "test-model-v1",
        wing: "work"
    ), now: Date(timeIntervalSince1970: 1_700_000_001))
    try await stampSeededEstate(storage: storage, newDatabase: newDatabase, owner: owner)
    // Close storage so the capture coordinator can open its own connection.
    await storage.close()
}

/// Build a capture dispatcher over a seeded scratch estate.
///
/// Returns the dispatcher and coordinator so tests can introspect the
/// coordinator directly (for the downstream-query invariant tests).
func makeDispatcher(layoutURL: URL) -> (
    dispatcher: ARIA_MCPDispatcher,
    captureCoord: CommunityCaptureCoordinator
) {
    // A transient record over the scratch directory: plaintext, identity in
    // memory, never written to any catalog file.
    let host = CommunityEstateHost(
        record: EstateRecord(name: layoutURL.lastPathComponent, directory: layoutURL, kind: .transient),
        kit: GeniusLocusKit(), ownerIdentifier: "com.mootx01.daemon.test")
    let coord = CommunityCaptureCoordinator(host: host, layoutURL: layoutURL)
    let providerState = CommunityProviderState(
        instanceIdentifier: UUID(uuidString: "A4000000-0000-0000-0000-000000000001")!,
        estateIdentifier: UUID()
    )
    let handler = CommunityContractDispatch(
        state: providerState,
        lifecycle: nil,
        capture: coord
    )
    let info = ARIA_MCPDispatcher.ServerInfo(name: "mootx01", version: "1.1.0")
    return (captureAuthenticatedDispatcher(info: info, handler: handler), coord)
}

/// Execute a tool call and return (response dict, JSONRPC error) — for error-path tests.
func callToolForError(
    _ dispatcher: ARIA_MCPDispatcher,
    name: String,
    arguments: JSONValue
) async -> (result: [String: JSONValue]?, error: (code: Int, message: String)?) {
    let req = JSONRPCRequest(
        id: .integer(1),
        method: "tools/call",
        params: .object(["name": .string(name), "arguments": arguments])
    )
    let resp = await dispatcher.handle(req)
    guard let r = resp else { return (nil, nil) }
    switch r.payload {
    case .result(let result):
        guard case .object(let outer) = result,
              case .object(let sc) = outer["structuredContent"] else {
            return (nil, nil)
        }
        return (sc, nil)
    case .error(let jsonrpcError):
        return (nil, (code: jsonrpcError.code, message: jsonrpcError.message))
    }
}

/// Helper: open a fresh (no-rooms) estate and return its scratch directory.
///
/// Creates the estate via raw LocusKit (bypassing the daemon lifecycle) to
/// simulate an empty estate that was NOT seeded at creation time.
func makeEmptyEstate() async throws -> CaptureScratch {
    let scratch = try CaptureScratch()
    do {
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratch.estateURL, busyTimeout: 5.0)
        )
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: scratch.estateURL))
        let storage = try SQLiteStorage(configuration: config)
        let owner = OwnerCredentials(ownerIdentifier: "empty-estate-seeder")
        _ = try await Estate.open(
            storage: storage,
            owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: testNow
        )
        try await stampSeededEstate(storage: storage, newDatabase: newDatabase, owner: owner)
        await storage.close()
    } catch {
        // The caller's defer is registered only after this function returns, so a
        // throw here must delete the scratch directory itself.
        scratch.remove()
        throw error
    }
    return scratch
}

/// Count non-tombstoned drawers in a wing/room by opening a read-only estate.
func countDrawers(in estateURL: URL, wing: String, room: String) async throws -> Int {
    let config = EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: estateURL, busyTimeout: 5.0)
    )
    let storage = try SQLiteStorage(configuration: config)
    defer { Task { await storage.close() } }
    let estate = try await Estate.open(
        storage: storage,
        owner: OwnerCredentials(ownerIdentifier: "count-drawers"),
        identityKeyStore: InMemoryEstateIdentityKeyStore(),
        now: testNow
    )
    let drawers = try await estate.drawersIn(wing: wing, room: room)
    return drawers.count
}
