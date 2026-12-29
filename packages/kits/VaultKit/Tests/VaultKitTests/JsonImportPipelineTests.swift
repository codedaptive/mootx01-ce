import Testing
import Foundation
import LocusKit
import GeniusLocusKit
@testable import VaultKit

// Over 150 lines: one suite for phases 3 and 4 of the import pipeline; its tests share one fixture seed file.

// Resume check against the estate (phase 3) and the pure frame build in file
// order (phase 4).
@Suite("JsonImportBridge resume check + frame build")
struct JsonImportPipelineTests: JsonImportEstateSuite {

    static let estateOwner = "jsonimportbridge-tests"

    private func fixtureFile() throws -> JsonSeedFile {
        let data = try Data(contentsOf: Self.fixtureSeedURL)
        return try JsonSeedFile.parse(data: data, limits: .default, now: Date(timeIntervalSince1970: 1_790_000_000))
    }

    // MARK: - Phase 3: resume check

    @Test("the resume check finds nothing present when no file lineage exists in the estate")
    func resumeCheckFreshEstate() async throws {
        let (kit, handle) = try await openEstate()
        let file = try fixtureFile()
        let present = try await JsonImportBridge(kit: kit).presentRecords(
            file: file, handle: handle, occupied: [], defaultWing: nil)
        #expect(present.isEmpty)
    }

    @Test("a lineage holding different content is a hard error naming the first diverging record")
    func resumeCheckNamesFirstDivergence() async throws {
        let (kit, handle) = try await openEstate()
        let file = try fixtureFile()
        // Occupy r0002 and r0003 with other content — the FIRST in file order
        // (r0002) must be named.
        for (index, id) in ["r0002", "r0003"].enumerated() {
            _ = try await kit.capture(handle, CaptureFrame(
                content: "not the seed's \(id)", channel: .importedFile, room: "rm",
                latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test",
                embeddingModelID: "no-embedding",
                lineageID: DrawerMapping.lineageID(forStableSourceKey: id)), now: Date(timeIntervalSince1970: 1_790_000_000 + Double(index)))
        }
        let occupied: Set<UUID> = [
            DrawerMapping.lineageID(forStableSourceKey: "r0002"),
            DrawerMapping.lineageID(forStableSourceKey: "r0003"),
        ]
        do {
            _ = try await JsonImportBridge(kit: kit).presentRecords(
                file: file, handle: handle, occupied: occupied, defaultWing: nil)
            Issue.record("expected lineage-collision error; the check passed")
        } catch let VaultKitError.adapterError(message) {
            #expect(message.contains("record[1]"), "first colliding record in file order; got: \(message)")
            #expect(message.contains("\"r0002\""), "colliding id must be named; got: \(message)")
            #expect(message.contains("lineage collision"), "got: \(message)")
        }
    }

    @Test("occupied snapshot covers active AND withdrawn lineages")
    func occupiedCoversActiveAndWithdrawn() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)

        // Active drawer at r0001's lineage.
        let activeDrawer = try await kit.capture(handle, CaptureFrame(
            content: "occupies r0001",
            channel: .importedFile,
            room: "rm",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "test",
            embeddingModelID: "no-embedding",
            lineageID: DrawerMapping.lineageID(forStableSourceKey: "r0001")), now: Date(timeIntervalSince1970: 1_790_000_000))

        // Withdrawn drawer at r0002's lineage.
        let withdrawnDrawer = try await kit.capture(handle, CaptureFrame(
            content: "occupies r0002",
            channel: .importedFile,
            room: "rm",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "test",
            embeddingModelID: "no-embedding",
            lineageID: DrawerMapping.lineageID(forStableSourceKey: "r0002")), now: Date(timeIntervalSince1970: 1_790_000_001))
        try await kit.withdraw(handle, WithdrawFrame(
            rowID: withdrawnDrawer.id, reason: "test-withdrawal"), now: Date(timeIntervalSince1970: 1_790_000_001))

        let occupied = try await bridge.occupiedLineageIDs(
            handle: handle,
            among: JsonImportBridge.seedLineageIDs(file: try fixtureFile())).lineageIDs
        #expect(occupied.contains(activeDrawer.lineageID))
        #expect(occupied.contains(withdrawnDrawer.lineageID))

        // And the fixture file collides on record[0] (id r0001).
        let file = try fixtureFile()
        do {
            _ = try await bridge.presentRecords(
                file: file, handle: handle, occupied: occupied, defaultWing: nil)
            Issue.record("expected lineage-collision error against the estate snapshot")
        } catch let VaultKitError.adapterError(message) {
            #expect(message.contains("record[0]"), "got: \(message)")
            #expect(message.contains("\"r0001\""), "got: \(message)")
        }
    }

    @Test("importSeed refuses an active, withdrawn (any tier) or erased lineage collision before any write")
    func importRefusesCollisionsBeforeAnyWrite() async throws {
        // The import and recall instant: one second after the occupying row's
        // capture, mutate, withdraw or expunge, so the recall sees those writes
        // as already made.
        let now = Date(timeIntervalSince1970: 1_790_000_001)
        for kind in ["active", "withdrawn", "withdrawn-restricted", "withdrawn-secret",
                     "withdrawn-untrusted", "erased"] {
            let (kit, handle) = try await openEstate()
            let bridge = JsonImportBridge(kit: kit)
            // The fixture's first record is r0001; occupy its lineage.
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: "occupies r0001 (\(kind))",
                channel: .importedFile,
                room: "rm",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "test",
                embeddingModelID: "no-embedding",
                sensitivity: kind == "withdrawn-restricted" ? .restricted
                    : kind == "withdrawn-secret" ? .secret : .normal,
                lineageID: DrawerMapping.lineageID(forStableSourceKey: "r0001")), now: Date(timeIntervalSince1970: 1_790_000_000))
            switch kind {
            case "withdrawn", "withdrawn-restricted", "withdrawn-secret", "withdrawn-untrusted":
                if kind == "withdrawn-untrusted" {
                    // Trust raised to the requiresConfirmation zone (raw >= 4).
                    try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .correctTrust(.derived)),
                        now: Date(timeIntervalSince1970: 1_790_000_000))
                }
                try await kit.withdraw(handle, WithdrawFrame(rowID: drawer.id, reason: "test"),
                                    now: Date(timeIntervalSince1970: 1_790_000_000))
            case "erased":
                _ = try await kit.expunge(handle, ExpungeFrame(
                    rowID: drawer.id, reason: "test", confirmation: true),
                    now: Date(timeIntervalSince1970: 1_790_000_000))
            default:
                break
            }
            do {
                _ = try await bridge.importSeed(
                    at: Self.fixtureSeedURL, into: handle, now: now)
                Issue.record("expected a lineage-collision error for the \(kind) lineage")
            } catch let VaultKitError.adapterError(message) {
                #expect(message.contains("lineage collision"), "\(kind): \(message)")
                #expect(message.contains("record[0]"), "\(kind): \(message)")
            }
            // Nothing else landed: the estate holds only the occupying row's
            // own history (none believed for the withdrawn/erased cases).
            let believed = try await kit.recall(
                handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 100),
                now: now)
            #expect(believed.count == (kind == "active" ? 1 : 0), "\(kind): no write before the refusal")
        }
    }

    // MARK: - Phase 4: pure frame build

    @Test("frame build is deterministic, file-ordered, and explicit-lineage")
    func frameBuildDeterministic() throws {
        let file = try fixtureFile()
        let first = JsonImportBridge.buildFrames(records: file.records, defaultWing: nil)
        let second = JsonImportBridge.buildFrames(records: file.records, defaultWing: nil)

        #expect(first.count == 3)
        // Field-by-field determinism (CaptureFrame is not Equatable).
        for (a, b) in zip(first, second) {
            #expect(a.content == b.content)
            #expect(a.lineageID == b.lineageID)
            #expect(a.eventTime == b.eventTime)
            #expect(a.wing == b.wing)
            #expect(a.room == b.room)
            #expect(a.kind == b.kind)
            #expect(a.sensitivity == b.sensitivity)
            #expect(a.exportability == b.exportability)
        }
        // File order, not sorted: r0001, r0002, r0003.
        let expectedLineages = ["r0001", "r0002", "r0003"]
            .map { DrawerMapping.lineageID(forStableSourceKey: $0) }
        #expect(first.map(\.lineageID) == expectedLineages)
        // Explicit event times ride through (no `now` in frames).
        #expect(first[0].eventTime == ISO8601DateFormatter().date(from: "2026-01-03T09:00:00Z"))
        // Sentinel UDC anchor exactly as buildChromaFrame: "000".
        #expect(first.allSatisfy { $0.latticeAnchor.udcCode == "000" })
        // Import provenance stamped.
        #expect(first.allSatisfy { $0.channel == .importedFile })
        #expect(first.allSatisfy { $0.provenanceChannel == .fileImport })
        #expect(first.allSatisfy { $0.sourceType == .imported })
    }

    @Test("default wing fills only records that omit wing")
    func frameBuildDefaultWing() throws {
        let file = try fixtureFile()
        let frames = JsonImportBridge.buildFrames(records: file.records, defaultWing: "SeedWing")
        // r0001 and r0003 carry explicit "Benchmark"; r0002 omits wing.
        #expect(frames[0].wing == "Benchmark")
        #expect(frames[1].wing == "SeedWing")
        #expect(frames[2].wing == "Benchmark")

        // With no default wing, the omitted record's frame carries nil
        // (the estate default wing applies at capture).
        let bare = JsonImportBridge.buildFrames(records: file.records, defaultWing: nil)
        #expect(bare[1].wing == nil)
    }
}
