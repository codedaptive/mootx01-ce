import Testing
import Foundation
import LocusKit
import GeniusLocusKit
@testable import VaultKit
import VaultKitTestSupport

extension ExchangeAdapterTests {

    /// Unconfirmed capture-inbox drawers, hydrated in full so provenance and
    /// channel fields are readable. Uses `filterChain: [.unconfirmed]`, so
    /// only the unconfirmed subset is returned, not all drawers. `now` is the
    /// recall instant: the caller's fixed instant, at or after its imports.
    private func currentDrawers(_ kit: GeniusLocusKit, _ handle: EstateHandle, now: Date) async throws -> [Drawer] {
        try await kit.recall(handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full), now: now)
    }

    // MARK: - End-to-end: adapter → bridge (the consolidated import path)

    @Test("import lands one drawer per entry with .importedFile channel and imported provenance")
    func importLandsDrawersWithProvenance() async throws {
        let (kit, handle) = try await ExchangeAdapterTestSupport.openEstate()
        let bridge = VaultBridge(
            kit: kit,
            adapter: ExchangeAdapter(),
            mapping: DrawerMapping())
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        let report = try await bridge.importVault(at: Self.fixtureURL, into: handle, now: now)

        #expect(report.drawersWritten == 3)
        #expect(report.drawersUpdated == 0)
        #expect(report.itemsSkipped == 0)

        let drawers = try await currentDrawers(kit, handle, now: now)
        #expect(drawers.count == 3)
        for drawer in drawers {
            // The retired GLK verb stamped `.typed`; the consolidated
            // path stamps the import channel + imported provenance.
            #expect(drawer.captureChannel == .importedFile)
            #expect(drawer.sourceType == .imported)
        }
    }

    @Test("re-import of the same fixture is idempotent — no duplicate drawers")
    func reImportIsIdempotent() async throws {
        let (kit, handle) = try await ExchangeAdapterTestSupport.openEstate()
        let bridge = VaultBridge(
            kit: kit,
            adapter: ExchangeAdapter(),
            mapping: DrawerMapping())
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        let first = try await bridge.importVault(at: Self.fixtureURL, into: handle, now: now)
        #expect(first.drawersWritten == 3)

        let second = try await bridge.importVault(at: Self.fixtureURL, into: handle, now: now)
        #expect(second.drawersWritten == 0)
        // Content is identical on re-import of the same fixture; the
        // idempotent guard fires for all 3 drawers: skippedUnchanged.
        #expect(second.drawersUpdated == 0)
        #expect(second.drawersSkippedUnchanged == 3)

        let drawers = try await currentDrawers(kit, handle, now: now)
        #expect(drawers.count == 3, "idempotent skip, not duplication, on re-import")
    }

    @Test("applied and dropped fields are correctly classified in the report (C-13, hard-close #29)")
    func droppedFieldsAreRecorded() async throws {
        let (kit, handle) = try await ExchangeAdapterTestSupport.openEstate()
        let bridge = VaultBridge(
            kit: kit,
            adapter: ExchangeAdapter(),
            mapping: DrawerMapping())
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        let report = try await bridge.importVault(at: Self.fixtureURL, into: handle, now: now)

        // drawer-001 carries facts, scope, kind "fact", 2-level pathComponents, tags
        // drawer-003 carries tags + kind "journal"
        //
        // All structured fields land in the substrate:
        //   - facts → KG facts (subject/predicate/object)
        //   - scope → KG facts (subject "scope:<key>")
        //   - pathComponents → full room path
        //   - tags → KG facts (subject "tag:<t>", predicate "tagged")
        //   - kind → KG fact (subject "record:kind", predicate "is") when != "note"
        //
        // fieldsDropped must be EMPTY for a fully-structured fixture: no quiet drop
        // path may remain.
        #expect(report.fieldsDropped["facts"] == nil,
                "facts land as KG facts — must not be tracked as dropped")
        #expect(report.fieldsDropped["scope"] == nil,
                "scope lands as KG facts — must not be tracked as dropped")
        #expect(report.fieldsDropped["pathComponents"] == nil,
                "pathComponents land as full room path — must not be tracked as dropped")
        #expect(report.fieldsDropped["tags"] == nil,
                "tags land as KG facts (hard-close #29-A) — must not be tracked as dropped")
        #expect(report.fieldsDropped["kind"] == nil,
                "kind lands as KG fact (hard-close #29-B) — must not be tracked as dropped")
        #expect(report.fieldsDropped.isEmpty,
                "all structured fields land — fieldsDropped must be empty for a fully-structured fixture")
    }
}
