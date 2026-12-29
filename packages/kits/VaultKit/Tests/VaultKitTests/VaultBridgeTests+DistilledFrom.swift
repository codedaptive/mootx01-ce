import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// VaultBridgeTests: _distilled_from export hygiene and its key ignored on import.
// Over 150 lines: one suite extension keeping the _distilled_from export and import tests together.

extension VaultBridgeTests {

    // MARK: - _distilled_from export hygiene + no-reconstruction on import

    /// A `_distilled_from` provenance tunnel (this test captures one directly)
    /// must round-trip
    /// export → import such that:
    ///   1. The exported vault note body does NOT contain the literal text
    ///      `_distilled_from` (the body-hygiene contract: provenance
    ///      edges are never injected into content), and no
    ///      `distilled_from_sources` frontmatter key is written.
    ///   2. After import, the drawer content is clean — no markdown link text.
    ///   3. NO `_distilled_from` tunnel is reconstructed on import.
    ///      A `distilled_from_sources` key in an old export is IGNORED.
    @Test("_distilled_from: export keeps body clean; import IGNORES distilled_from_sources and creates NO tunnels")
    func distilledFromProvenanceRoundTrips() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let now = Date(timeIntervalSince1970: 1_750_000_000)

        // Capture a source drawer (simulates a raw memory that was distilled).
        let sourceFrame = CaptureFrame(
            content: "Original source memory content.",
            channel: .typed,
            room: "raw-memories",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "test",
            embeddingModelID: "none",
            eventTime: now
        )
        let sourceDrawer = try await kit.capture(handle, sourceFrame, mode: .regular, now: now)

        // Capture a factoid drawer in "_distilled" (simulates a distillation job's output).
        let factoidContent = "Distilled factoid: the essence of the source."
        let factoidFrame = CaptureFrame(
            content: factoidContent,
            channel: .typed,
            room: "_distilled",
            latticeAnchor: LatticeAnchor(udcCode: "001"),
            addedBy: "distillation-daemon",
            embeddingModelID: "none",
            eventTime: now
        )
        let factoidDrawer = try await kit.capture(handle, factoidFrame, mode: .regular, now: now)

        // Create the _distilled_from provenance tunnel (factoid → source).
        // Resolve display names for the captured drawers.
        let sourceNames = try await resolveNames(sourceDrawer, kit: kit, handle: handle)
        let factoidNames = try await resolveNames(factoidDrawer, kit: kit, handle: handle)
        let provenanceFrame = TunnelCaptureFrame(
            sourceWing: factoidNames.wing,
            sourceRoom: "_distilled",
            targetWing: sourceNames.wing,
            targetRoom: sourceNames.room,
            label: "_distilled_from",
            addedBy: "distillation-daemon",
            sourceDrawerId: factoidDrawer.id,
            targetDrawerId: sourceDrawer.id,
            kind: .references,
            originClass: .derived
        )
        _ = try await kit.captureTunnel(handle, provenanceFrame, now: now)

        // Export the estate to the vault.
        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        _ = try await bridge.export(estate: handle, to: vault, scope: .believed, now: now)

        // --- Assertion 1: the factoid vault file must NOT contain _distilled_from text ---
        // Find the factoid note file (it is in the _distilled room). Use allObjects to
        // collect synchronously before the async suspension point so Swift concurrency
        // is happy (NSEnumerator.makeIterator is unavailable from async contexts).
        let vaultFiles = FileManager.default.enumerator(
            at: vault,
            includingPropertiesForKeys: [.isRegularFileKey],
            options: [.skipsHiddenFiles]
        )?.allObjects as? [URL] ?? []
        let factoidFileURL = vaultFiles.first { url in
            url.pathExtension == "md" &&
            url.deletingLastPathComponent().lastPathComponent == "_distilled"
        }
        let factoidFile = try #require(factoidFileURL, "factoid vault file must exist under _distilled/")
        let factoidFileText = try String(contentsOf: factoidFile, encoding: .utf8)
        #expect(!factoidFileText.contains("_distilled_from"),
                "Bug N: factoid vault file must NOT contain '_distilled_from' link text in body")
        // Export does not write the `distilled_from_sources` frontmatter key.
        // The import path ignores it in old exports (see Assertion 3 below).
        #expect(!factoidFileText.contains("distilled_from_sources"),
                "export must NOT emit the 'distilled_from_sources' frontmatter key")

        // --- Assertion 2: re-import into a fresh estate, assert clean content ---
        let (kit2, handle2) = try await openEstate()
        let bridge2 = VaultBridge(kit: kit2, mapping: DrawerMapping())
        _ = try await bridge2.importVault(at: vault, into: handle2, now: now)

        let importedDrawers = try await kit2.recall(
            handle2,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, limit: 10_000_000),
            now: now
        )
        // Resolve display names for imported drawers to find the factoid by room.
        let importedNodeNames = try await resolveNames(importedDrawers, kit: kit2, handle: handle2)
        let importedFactoid = importedDrawers.first { importedNodeNames[$0.parentNodeId]?.room == "_distilled" }
        let factoid = try #require(importedFactoid, "factoid drawer must be imported")

        // Content must be the original factoid text, with no link appended.
        #expect(factoid.content == factoidContent,
                "Bug N: factoid content must be clean after round-trip — no '_distilled_from' link appended")
        #expect(!factoid.content.contains("_distilled_from"),
                "Bug N: factoid content must not contain the provenance link text")

        // --- Assertion 3: NO _distilled_from tunnel is reconstructed ---
        // Export dropped the `_distilled_from` link, so the import has none to rebuild
        // the tunnel from; a `distilled_from_sources` key in an old export is ignored.
        let factoidImportNames = importedNodeNames[factoid.parentNodeId] ?? (wing: "", room: "")
        let importedTunnels = try await kit2.recallTunnels(handle2, wing: factoidImportNames.wing)
        let provenanceTunnels = importedTunnels.filter { $0.label == "_distilled_from" }
        #expect(provenanceTunnels.isEmpty,
                "import must NOT reconstruct _distilled_from tunnels")
    }

    /// A hand-written vault note carrying a `distilled_from_sources:` frontmatter
    /// key imports as one drawer holding its body; the key is inert, so no
    /// tunnel of any label is stored.
    @Test("import ignores a hand-written distilled_from_sources key: body-only drawer, no stored tunnels")
    func importIgnoresDistilledFromSourcesKey() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        try write("""
            ---
            wing: notes
            room: inbox
            distilled_from_sources: notes/raw-memories;notes/archive
            ---
            A hand-written note with no links.

            """, to: vault.appendingPathComponent("inbox/handwritten.md"))

        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        let now = Date(timeIntervalSince1970: 1_750_000_000)
        let report = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(report.drawersWritten == 1)
        #expect(report.tunnelsCreated == 0)

        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, limit: 10_000_000),
            now: now
        )
        let names = try await resolveNames(drawers, kit: kit, handle: handle)
        let drawer = try #require(drawers.first { names[$0.parentNodeId]?.room == "inbox" })
        #expect(drawer.content == "A hand-written note with no links.\n")

        let wing = try #require(names[drawer.parentNodeId]?.wing)
        // recallTunnels adds read-time containment tunnels from the node tree; only stored ones count.
        let storedTunnels = try await kit.recallTunnels(handle, wing: wing)
            .filter { $0.addedBy != "nodeTopologyProvider" }
        #expect(storedTunnels.isEmpty)
    }
}
