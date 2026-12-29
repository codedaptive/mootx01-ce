// PalacePumpLiveTests.swift
//
// Live scratch-pump test, the Swift twin of the Rust
// `palace_pump_live::live_pump_to_scratch_palace_verifies_every_item`. It pumps
// a three-note in-memory estate into a SCRATCH MemPalace palace under a fresh
// temp directory, never the real ~/.mempalace palace, over a real
// `mempalace-mcp` process, and checks every note wrote and verified by its
// `get_drawer` round trip.
//
// It is OFF by default. The palace and knowledge graph go to the scratch dir,
// but `mempalace-mcp` always appends to the real ~/.mempalace/wal, so the test
// runs only when MOOT_LIVE_PALACE_PUMP=1 is set. Opted in, it fails if
// `mempalace-mcp` is not on PATH.
//
//   make test-one DIR=packages/kits/VaultKit GROUP=integration \
//       ZONE_TEST_KEY_VARS=MOOT_LIVE_PALACE_PUMP MOOT_LIVE_PALACE_PUMP=1 \
//       SWIFT_TEST_ARGS="--filter PalacePumpLiveTests"
//
// ZONE_TEST_KEY_VARS puts the opt-in variable into the test record's key, so a
// cached plain run never answers the opted-in run.
//
// Parity: the Rust twin is `#[ignore]`
// (rust/tests/integration/palace_pump_live.rs:85), opt in with `-- --ignored`
// (its run command, :13); it also asserts the binary is on PATH.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
@testable import VaultKit

@Suite("PalacePumpLiveTests")
struct PalacePumpLiveTests {

    /// Whether the run opted in with MOOT_LIVE_PALACE_PUMP=1.
    static var optedIn: Bool {
        ProcessInfo.processInfo.environment["MOOT_LIVE_PALACE_PUMP"] == "1"
    }

    /// Whether a `mempalace-mcp` executable is on PATH.
    static var mempalaceOnPath: Bool {
        let path = ProcessInfo.processInfo.environment["PATH"] ?? ""
        return path.split(separator: ":").contains {
            FileManager.default.isExecutableFile(atPath: "\($0)/mempalace-mcp")
        }
    }

    private static let now = Date(timeIntervalSince1970: 1_765_000_000)

    private func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mp-pump-live")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        return (kit, try await kit.open(storage: storage, owner: owner, now: Self.now))
    }

    /// Three notes across two room depths and three sensitivity tiers, so the
    /// pump exercises wing/room derivation and the Private tier the
    /// `.believedIncludingPrivate` scope admits.
    private func captureSmallEstate(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
        let notes: [(room: String, content: String, sensitivity: AdjectiveSensitivity)] = [
            ("research/chem", "Benzene is an aromatic ring.", .normal),
            ("research/bio", "Mitochondria are the powerhouse.", .elevated),
            ("journal", "Today the pump shipped.", .restricted),
        ]
        for note in notes {
            _ = try await kit.capture(handle, CaptureFrame(
                content: note.content, channel: .typed, room: note.room,
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "mp-pump-live", embeddingModelID: "test-v1",
                sensitivity: note.sensitivity),
                now: Self.now)
        }
    }

    @Test("live pump to a scratch palace verifies every item",
          .enabled(if: Self.optedIn, "opt-in: set MOOT_LIVE_PALACE_PUMP=1"))
    func livePumpToScratchPalaceVerifiesEveryItem() async throws {
        try #require(Self.mempalaceOnPath, "MOOT_LIVE_PALACE_PUMP=1 needs mempalace-mcp on PATH")
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("mp-pump-swift-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: scratch) }
        let palace = scratch.appendingPathComponent("palace")
        try FileManager.default.createDirectory(at: palace, withIntermediateDirectories: true)

        let (kit, handle) = try await openEstate()
        try await captureSmallEstate(kit, handle)

        // The palace path goes as both the argument and the environment variable,
        // so the server never falls back to the real ~/.mempalace palace.
        let client = MCPStdioClient(
            program: "mempalace-mcp",
            args: ["--palace", palace.path],
            env: ["MEMPALACE_PALACE_PATH": palace.path])
        let queue = QueueKit(backend: try FilesystemBackend(
            root: scratch.appendingPathComponent("queue"), hlcGenerator: HLCGenerator(nodeID: 1)))
        let pump = PalacePump(client: client, queue: queue, delayPerItem: 0, now: { Self.now })

        // The server process is stopped on every path, a failed run included.
        let result: PalacePumpResult
        do {
            try await client.connect()
            result = try await pump.run(estate: handle, kit: kit, scope: .believedIncludingPrivate, now: Self.now)
        } catch {
            await client.disconnect()
            throw error
        }
        await client.disconnect()

        #expect(result.items.count == 3, "all notes pumped")
        #expect(result.failedCount == 0, "no write failures")
        #expect(result.verifiedCount == 3, "every item verified by get_drawer")
        for item in result.items {
            #expect(item.drawerID != nil, "\(item.sourceKey) got a drawer id")
            #expect(item.verified, "\(item.sourceKey) verified")
        }
    }
}
