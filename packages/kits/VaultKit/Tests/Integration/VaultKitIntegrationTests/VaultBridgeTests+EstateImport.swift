import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import VaultKitTestSupport
@testable import VaultKit

extension VaultBridgeTests: VaultBridgeEstateFixtures {

    // MARK: - Import writes drawers + tunnels

    @Test("import writes drawers with .importedFile channel and .imported/.references tunnels")
    func importWritesDrawersAndTunnels() async throws {
        let (kit, handle) = try await openEstate()
        let vault = try seedVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let report = try await bridge.importVault(at: vault, into: handle, now: now)

        #expect(report.drawersWritten == 1)
        #expect(report.drawersUpdated == 0)
        #expect(report.tunnelsCreated == 1)
        #expect(report.itemsSkipped == 0)

        let drawers = try await currentDrawers(kit, handle, now: now)
        #expect(drawers.count == 1)
        let drawer = try #require(drawers.first)
        #expect(drawer.captureChannel == .importedFile)
        let drawerNames = try await resolveNames(drawer, kit: kit, handle: handle)
        #expect(drawerNames.room == "research")
        #expect(drawer.featureFlags.contains(.hasLinks))

        let tunnels = try await kit.recallTunnels(handle, wing: drawerNames.wing)
        // Filter by originClass == .imported to exclude synthetic containment
        // tunnels injected by NodeTopologyProvider (tree edges surfaced as
        // .references tunnels with label "containment").
        let refs = tunnels.filter { $0.kind == .references && $0.originClass == .imported }
        #expect(refs.count == 1)
        let ref = try #require(refs.first)
        #expect(ref.originClass == .imported)
        #expect(ref.label == "Benzene")
    }

    // MARK: - Idempotency

    @Test("re-import is idempotent: drawer count stable, no dup reference tunnels")
    func reimportIsIdempotent() async throws {
        let (kit, handle) = try await openEstate()
        let vault = try seedVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        let first = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(first.drawersWritten == 1)
        #expect(first.drawersUpdated == 0)

        let second = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(second.drawersWritten == 0)
        // Content is unchanged between first and second import of the same vault;
        // the idempotent guard must fire → skippedUnchanged, NOT updated/superseded.
        #expect(second.drawersUpdated == 0)
        #expect(second.drawersSkippedUnchanged == 1)
        #expect(second.tunnelsCreated == 0)        // de-duplicated

        // Currently-believed drawer count is stable at 1.
        let drawers = try await currentDrawers(kit, handle, now: now)
        #expect(drawers.count == 1)

        // Reference tunnel count is stable at 1.
        let drawer = try #require(drawers.first)
        let drawerNames = try await resolveNames(drawer, kit: kit, handle: handle)
        // Filter by originClass == .imported to exclude synthetic containment
        // tunnels from NodeTopologyProvider (tree edges).
        let refs = try await kit.recallTunnels(handle, wing: drawerNames.wing)
            .filter { $0.kind == .references && $0.originClass == .imported }
        #expect(refs.count == 1)
    }

    // MARK: - I-5 guard

    @Test("note with empty content is skipped, never emitted as a frame")
    func emptyContentSkipped() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        // Frontmatter only, empty body.
        try write("---\nroom: r\n---\n", to: vault.appendingPathComponent("Empty.md"))

        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let report = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(report.itemsSkipped == 1)
        #expect(report.drawersWritten == 0)

        let drawers = try await currentDrawers(kit, handle, now: now)
        #expect(drawers.isEmpty)
    }

    @Test("capture rejects a frame missing the I-5 udcCode (the guard the bridge satisfies)")
    func captureRejectsEmptyUDC() async throws {
        let (kit, handle) = try await openEstate()
        let badFrame = CaptureFrame(
            content: "x",
            channel: .importedFile,
            room: "r",
            latticeAnchor: LatticeAnchor(udcCode: ""),   // I-5 violation
            addedBy: "a",
            embeddingModelID: "m"
        )
        await #expect(throws: (any Error).self) {
            _ = try await kit.capture(handle, badFrame, now: Date(timeIntervalSince1970: 1_750_000_000))
        }
    }

    // MARK: - Seam classification: the GeniusLocusKit capture seam classifies imported drawers

    /// Classification of imported drawers is owned by the GeniusLocusKit capture
    /// seam (R-118). VaultKit has no classification flag. A note with no
    /// frontmatter `udc` files under the "000" sentinel, and the seam resolves
    /// that sentinel through EideticLib before the write. The fixture body is the
    /// single token `chemistry`, which shared vector `chemistry_single_token`
    /// resolves to UDC "540", so the stored drawer must carry "540", not the
    /// sentinel. The VaultKit report still counts the note as unclassified,
    /// because the note carried no explicit `udc`.
    @Test("imported drawer with no frontmatter udc is classified by the capture seam (chemistry -> 540)")
    func importedDrawerClassifiedBySeam() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        // One note, no frontmatter, body exactly `chemistry`.
        try write("chemistry", to: vault.appendingPathComponent("Chem/Chemistry.md"))

        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let report = try await bridge.importVault(at: vault, into: handle, now: now)
        // VaultKit's own counters: no explicit frontmatter udc, so unclassified.
        #expect(report.fdcClassified == 0)
        #expect(report.fdcUnclassified == 1)

        let drawers = try await currentDrawers(kit, handle, now: now)
        #expect(drawers.count == 1)
        let drawer = try #require(drawers.first)
        // The seam replaced the sentinel: "chemistry" -> "540", not "000".
        #expect(
            drawer.udcCode == "540",
            "capture seam must classify the imported drawer: chemistry -> 540, not the 000 sentinel"
        )
    }

    // MARK: - Review gate: selection equivalence

    /// Bridge level: `reconcileSelection` (the dry-run's surfaced set) and
    /// `importVaultReconciling` (apply's imported set) must return the identical
    /// selection for identical inputs. The review gate holds because both run one
    /// shared missing-set computation. Also asserts `reconcileSelection` imports nothing.
    @Test func reconcileSelectionMatchesApplySelectedPaths() async throws {
        let (kit, handle) = try await openEstate()
        let vaultURL = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vaultURL) }

        // Two foreign notes the estate does not hold, plus one candidate
        // (caller-declared changed path) that is also on disk.
        try write("# Foreign one", to: vaultURL.appendingPathComponent("ForeignOne.md"))
        try write("# Foreign two", to: vaultURL.appendingPathComponent("ForeignTwo.md"))
        try write("# Changed", to: vaultURL.appendingPathComponent("Changed.md"))
        let allPaths: Set<String> = ["ForeignOne.md", "ForeignTwo.md", "Changed.md"]
        let candidates: Set<String> = ["Changed.md"]

        let bridge = VaultBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        // Dry-run half: selection only, no import.
        let surfaced = try await bridge.reconcileSelection(
            allPaths: allPaths, candidatePaths: candidates, into: handle, now: now)
        #expect(surfaced == allPaths,
                "empty estate: candidates ∪ missing must be every vault path; got \(surfaced)")
        let afterDryRun = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: now)
        #expect(afterDryRun.isEmpty, "reconcileSelection must import nothing")

        // Apply half: identical selection, and the import actions exactly it.
        let outcome = try await bridge.importVaultReconciling(
            at: vaultURL,
            allPaths: allPaths,
            candidatePaths: candidates,
            into: handle,
            now: now)
        #expect(outcome.selectedPaths == surfaced,
                "apply must import exactly the surfaced set; surfaced \(surfaced), imported \(outcome.selectedPaths)")
        #expect(outcome.report.drawersWritten == 3)

        // Once the estate holds the notes, the selection collapses to the
        // caller's candidates alone — the missing set converged to empty.
        let converged = try await bridge.reconcileSelection(
            allPaths: allPaths, candidatePaths: [], into: handle, now: now)
        #expect(converged.isEmpty,
                "estate now holds every path; missing set must be empty, got \(converged)")
    }
}
