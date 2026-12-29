import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

/// Persistence behaviour tests for the ARIA_MCP SQLite backend.
///
/// Covers both storage backends (in-memory and SQLite) at the
/// storage-construction level, and exercises the full GLK-layer round-trip
/// over a real SQLite file:
///
///   1. Open a SQLiteStorage at a temp path, seed a GeniusLocusKit estate.
///   2. Capture a drawer through the GLK verb surface.
///   3. Close the kit; discard the handle.
///   4. Open a FRESH kit and a FRESH storage against the SAME path.
///   5. Verify the drawer is still present via recall.
///
/// The round-trip: write → teardown → fresh server at the same path → estate
/// recall finds the drawer.
///
/// Seam note: the ToolDispatcher / ARIA_MCPDispatcher construction seam takes a
/// pre-opened handle; the library has no "open a new dispatcher from a path"
/// helper. The round-trip is therefore at the GLK layer, which is the actual
/// persistence seam. Dispatcher-level coverage lives in ServerTests.
///
/// `.serialized`: tests interact with the filesystem; keep them sequential
/// to avoid temp-file collisions and to preserve sqlite WAL state.
@Suite("Persistence", .serialized, .scratchDirectory)
struct PersistenceTests {

    // MARK: - Helpers

    /// A fresh database path under the test's scratch directory. The directory
    /// is created; the database file itself is created by SQLiteStorage on first open.
    private func tempDBURL() throws -> URL {
        let dir = ScratchDirectory.active
            .appendingPathComponent("PersistenceTests", isDirectory: true)
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.appendingPathComponent("test.sqlite")
    }

    /// Open a SQLiteStorage-backed GLK estate at `url`. Returns the kit and
    /// handle. Follows the create-then-open sequence AriaMCPMain uses for
    /// SQLite estates.
    private func openSQLiteEstate(url: URL) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "persistence-tests")
        let configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        )
        // SQLiteStorage init is throwing; an unusable path surfaces here.
        let storage = try SQLiteStorage(configuration: configuration)
        // Estate.create opens the schema idempotently (upserts on the
        // manifest table) and stamps the owner identifier. Safe to call
        // on a fresh file and on an existing file.
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: fixtureCaptureInstant)
        return (kit, handle)
    }

    // MARK: - Config behaviour: in-memory backend

    /// InMemoryStorage opens and accepts a capture.
    @Test func testInMemoryEstateAcceptsCapture() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "persistence-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: fixtureCaptureInstant)

        let frame = CaptureFrame(
            content: "in-memory config behaviour test",
            channel: .typed,
            room: "persistence-tests",
            latticeAnchor: .udc("000"),
            addedBy: "persistence-tests",
            embeddingModelID: "test-model-v1"
        )
        let drawer = try await kit.capture(handle, frame, now: fixtureCaptureInstant)
        #expect(drawer.content == "in-memory config behaviour test")
    }

    // MARK: - Config behaviour: SQLite storage construction

    /// SQLiteStorage can be constructed at a valid path.
    /// This verifies the storage-constructor leg without a full round-trip.
    @Test func testSQLiteStorageConstructsAtValidPath() throws {
        let url = try tempDBURL()
        let configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        )
        // If the path is valid, construction succeeds without throwing.
        #expect(throws: Never.self) {
            _ = try SQLiteStorage(configuration: configuration)
        }
        // The SQLite file is created on first schema open, which happens
        // in Estate.create/open. Construction alone does not necessarily
        // create the file — that is SQLiteStorage's documented behaviour.
        // No assertion on file existence here; the round-trip test covers
        // actual persistence.
    }

    // MARK: - Persistence round-trip (the key test)

    /// Full GLK-layer round-trip over SQLite:
    ///   open → capture → close → reopen → recall finds drawer.
    @Test func testSQLiteEstateRoundTrip() async throws {
        let dbURL = try tempDBURL()
        let capturedContent = "persistence-round-trip-\(UUID().uuidString)"

        // ── Phase 1: open, capture, close ──────────────────────────────────

        do {
            let (kit, handle) = try await openSQLiteEstate(url: dbURL)

            let frame = CaptureFrame(
                content: capturedContent,
                channel: .typed,
                room: "persistence-tests",
                latticeAnchor: .udc("000"),
                addedBy: "persistence-tests",
                embeddingModelID: "test-model-v1"
            )
            let drawer = try await kit.capture(handle, frame, now: fixtureCaptureInstant)
            // Verify the drawer was captured before teardown.
            #expect(drawer.content == capturedContent)
            let names = try await kit.resolveNodeNames(handle, parentNodeIds: [drawer.parentNodeId])
            #expect(names[drawer.parentNodeId]?.room == "persistence-tests")

            // Close the estate through the kit; the storage backend is
            // dropped when `kit` and `handle` go out of scope at end of
            // this `do` block. SQLite WAL frames are flushed on
            // SQLiteConnection.close(), which SQLiteBackend.close() calls.
            try await kit.close(handle)
        }

        // ── Phase 2: fresh kit, same path, recall finds the drawer ─────────

        do {
            let (kit2, handle2) = try await openSQLiteEstate(url: dbURL)

            // .full hydration is required to read the content blob — .structured
            // returns only bitmap + structured fields (no blob reads), so content
            // would be empty and the assertion would fail. This is the correct
            // hydration level for a round-trip content verification test.
            let recallFrame = RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .full,
                limit: nil,
                ordering: .byEventTimeDesc
            )
            let drawers = try await kit2.recall(handle2, recallFrame, now: fixtureCaptureInstant)

            // The captured drawer must survive across the lifecycle boundary.
            let found = drawers.first(where: { $0.content == capturedContent })
            #expect(found != nil, "drawer written in phase 1 not found after reopen")
            if let found {
                let names2 = try await kit2.resolveNodeNames(handle2, parentNodeIds: [found.parentNodeId])
                #expect(names2[found.parentNodeId]?.room == "persistence-tests")
            }

            try await kit2.close(handle2)
        }
    }

    // MARK: - Parent directory creation pattern

    /// The caller creates the parent directory before SQLiteStorage is
    /// constructed, as AriaMCPMain does via FileManager.createDirectory.
    /// This test covers that pattern.
    @Test func testParentDirectoryCreationPattern() throws {
        let base = ScratchDirectory.active
            .appendingPathComponent("PersistenceTests-mkdir-\(UUID().uuidString)", isDirectory: true)
            .appendingPathComponent("nested", isDirectory: true)
        let dbURL = base.appendingPathComponent("estate.sqlite")

        // Simulate what AriaMCPMain does: create parent dirs, then
        // construct SQLiteStorage.
        try FileManager.default.createDirectory(at: base, withIntermediateDirectories: true)
        let configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        )
        #expect(throws: Never.self) {
            _ = try SQLiteStorage(configuration: configuration)
        }
    }

    // MARK: - Bare-filename edge case

    /// A bare filename (no directory component) needs no parent-directory
    /// creation — the startup guard skips createDirectory entirely. SQLiteStorage
    /// must open such a path directly. An explicit base resolves the bare name
    /// without changing the process working directory shared by other suites.
    @Test func testBareFilenameNeedsNoParentCreation() throws {
        let dir = ScratchDirectory.active
            .appendingPathComponent("PersistenceTests-bare-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        #expect(FileManager.default.fileExists(atPath: dir.path))

        // Mirror the startup guard: a bare name contains no "/", so no
        // directory is created for it. Resolve it relative to the scratch base.
        let bareName = "estate.sqlite"
        #expect(!bareName.contains("/"))
        let configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: URL(fileURLWithPath: bareName, relativeTo: dir), busyTimeout: 5.0)
        )
        #expect(throws: Never.self) {
            _ = try SQLiteStorage(configuration: configuration)
        }
        #expect(FileManager.default.fileExists(atPath: dir.appendingPathComponent(bareName).path))
    }
}
