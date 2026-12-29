import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit

/// Tests for the public frame-aware by-id load,
/// `Estate.getDrawers(ids:matchingFrame:hydrationLevel:)`.
///
/// GLK's RecallDirector builds its drawerIndex with it, so corpus-lane candidates
/// drop exactly the frame-excluded set (e.g. `.withdrawn` under the default
/// `.currentlyBelieve`) and still surface under a `.usedToBelieve` override.
/// `loadedIDs` lets callers gate a drop on load success: a not-loaded id is
/// degraded, not dropped.
@Suite("Frame-aware by-id load — getDrawers(matchingFrame:)", .scratchDirectory)
struct FrameAwareByIdLoadTests {

    private func makeEstate() async throws -> Estate {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-frameload-tests-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        return try await Estate.create(storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"), now: TestInstant.now)
    }

    private func frame(_ chain: [Filter]) -> RecallFrame {
        RecallFrame(filterChain: chain, hydrationLevel: .structured,
                    ordering: .byEventTimeDesc)
    }

    private func capture(_ estate: Estate, _ content: String) async throws -> Drawer {
        try await estate.capture(CaptureFrame(
            content: content, channel: .typed, room: "r",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "t", embeddingModelID: "m"), now: Date(timeIntervalSince1970: 1_700_000_000))
    }

    @Test("default frame admits active, drops withdrawn; both load")
    func defaultFrameDropsWithdrawn() async throws {
        let estate = try await makeEstate()
        let active = try await capture(estate, "active one")
        let gone = try await capture(estate, "withdrawn one")
        try await estate.withdraw(rowID: gone.id, reason: "test", now: TestInstant.now)

        let res = try await estate.getDrawers(
            ids: [active.id, gone.id], matchingFrame: frame([.unconfirmed]),
            hydrationLevel: .structured)

        // Both rows physically loaded.
        #expect(res.loadedIDs == Set([active.id, gone.id]),
            "both rows must load regardless of frame filter; got \(res.loadedIDs)")
        // Only the active drawer is frame-admissible under the default
        // (`.currentlyBelieve` implied — withdrawn is Cluster B, excluded).
        #expect(res.admissible.map(\.id) == [active.id],
            "default frame must admit only the active drawer; got \(res.admissible.map(\.id))")
    }

    @Test("`.usedToBelieve` frame admits the withdrawn drawer (not a hardcode)")
    func usedToBelieveAdmitsWithdrawn() async throws {
        let estate = try await makeEstate()
        let active = try await capture(estate, "active one")
        let gone = try await capture(estate, "withdrawn one")
        try await estate.withdraw(rowID: gone.id, reason: "test", now: TestInstant.now)

        let res = try await estate.getDrawers(
            ids: [active.id, gone.id],
            matchingFrame: frame([.unconfirmed, .usedToBelieve]),
            hydrationLevel: .structured)

        // The override surfaces the withdrawn (Cluster B) drawer and excludes the
        // active (Cluster A) one — proving the filter is the FRAME's, not a constant.
        #expect(res.admissible.map(\.id) == [gone.id],
            "a .usedToBelieve frame must admit the withdrawn drawer and exclude the active one; got \(res.admissible.map(\.id))")
        #expect(res.admissible.first?.state == .withdrawn,
            "the admitted drawer must be in .withdrawn state")
    }

    @Test("a non-existent id is absent from loadedIDs (degrade, not drop)")
    func missingIdNotLoaded() async throws {
        let estate = try await makeEstate()
        let active = try await capture(estate, "active one")
        let ghost = UUID().uuidString

        let res = try await estate.getDrawers(
            ids: [active.id, ghost], matchingFrame: frame([.unconfirmed]),
            hydrationLevel: .structured)

        // The ghost id did not load — it is absent from BOTH sets, so a caller
        // gating a drop on load success will DEGRADE it (keep), never drop it.
        #expect(!res.loadedIDs.contains(ghost),
            "a non-existent id must be absent from loadedIDs; got \(res.loadedIDs)")
        #expect(res.loadedIDs == Set([active.id]))
        #expect(res.admissible.map(\.id) == [active.id])
    }

    /// The body-search chain the two bitmapOnly tests share: a content
    /// predicate that only the body of the "needle text" drawer satisfies.
    private func needleFrame() -> RecallFrame {
        RecallFrame(filterChain: [.currentlyBelieve, .unconfirmed, .contentMatches("needle")],
                    hydrationLevel: .bitmapOnly, ordering: .byEventTimeDesc)
    }

    /// The content predicate forces a `.full` load so it matches on the real body;
    /// the `.bitmapOnly` result carries no body (spec B-6).
    @Test("bitmapOnly + content predicate: filters on the body, returns empty bodies")
    func bitmapOnlyContentPredicateFiltersOnBodyAndReturnsNone() async throws {
        let estate = try await makeEstate()
        let alpha = try await capture(estate, "needle text")
        let other = try await capture(estate, "haystack")

        let res = try await estate.getDrawers(
            ids: [alpha.id, other.id], matchingFrame: needleFrame(),
            hydrationLevel: .bitmapOnly)

        #expect(res.admissible.map(\.id) == [alpha.id],
            "only the drawer whose body holds 'needle' is admissible; got \(res.admissible.map(\.id))")
        #expect(res.admissible.map(\.content) == [""],
            "a bitmapOnly caller receives the row without its body")
        // Clearing the body keeps every other column: the row equals the same
        // row read at `.full` in everything but `content` (compared against the
        // stored row, since storage holds event times at second precision).
        let full = try await estate.getDrawers(
            ids: [alpha.id], matchingFrame: needleFrame(), hydrationLevel: .full)
        let stored = try #require(full.admissible.first)
        let cleared = try #require(res.admissible.first)
        #expect(stored.content == "needle text")
        #expect(cleared.parentNodeId == stored.parentNodeId)
        #expect(cleared.eventTime == stored.eventTime)
        #expect(cleared.filedAt == stored.filedAt)
        #expect(cleared.adjectiveBitmap == stored.adjectiveBitmap)
        #expect(cleared.operationalBitmap == stored.operationalBitmap)
        #expect(cleared.provenance == stored.provenance)
        #expect(cleared.lineageID == stored.lineageID)
        #expect(cleared.udcCode == stored.udcCode)
        #expect(res.loadedIDs == Set([alpha.id, other.id]))
    }

    /// The same contract on the counted hydration path,
    /// `hydrateWithSensitivityCount(ids:matchingFrame:hydrationLevel:)`, with a
    /// `.full` control: the same frame at `.full` returns the body.
    @Test("hydrateWithSensitivityCount at bitmapOnly + content predicate returns empty bodies")
    func countedHydrationBitmapOnlyContentPredicateReturnsNoBody() async throws {
        let estate = try await makeEstate()
        let alpha = try await capture(estate, "needle text")
        let other = try await capture(estate, "haystack")

        let bitmapOnly = try await estate.hydrateWithSensitivityCount(
            ids: [alpha.id, other.id], matchingFrame: needleFrame(), hydrationLevel: .bitmapOnly)
        #expect(bitmapOnly.rows.map(\.id) == [alpha.id])
        #expect(bitmapOnly.rows.map(\.content) == [""])

        let full = try await estate.hydrateWithSensitivityCount(
            ids: [alpha.id, other.id], matchingFrame: needleFrame(), hydrationLevel: .full)
        #expect(full.rows.map(\.id) == [alpha.id])
        #expect(full.rows.map(\.content) == ["needle text"])
    }
}
