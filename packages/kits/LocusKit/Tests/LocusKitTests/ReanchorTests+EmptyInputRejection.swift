// ReanchorTests+EmptyInputRejection.swift: the empty wing, room and UDC rejection tests of ReanchorTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension ReanchorTests {

    // MARK: - Reanchor rejects an empty or whitespace-only wing

    /// `Estate.reanchor` with `toWing: ""` must throw `invalidContent`.
    ///
    /// An empty wing string would create a nameless wing node and violate
    /// the non-empty invariant the capture path enforces. The guard therefore
    /// rejects an empty string, not only nil.
    @Test("Estate.reanchor: empty toWing is rejected with invalidContent")
    func reanchorRejectsEmptyWing() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)

        await #expect(throws: LocusKitError.self) {
            try await estate.reanchor(rowID: drawer.id, toWing: "", now: TestInstant.now)
        }
    }

    /// `Estate.reanchor` with `toWing: "   "` (whitespace-only) must also
    /// throw `invalidContent`. Whitespace-only is equivalent to empty for
    /// the wing name invariant.
    @Test("Estate.reanchor: whitespace-only toWing is rejected with invalidContent")
    func reanchorRejectsWhitespaceWing() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)

        await #expect(throws: LocusKitError.self) {
            try await estate.reanchor(rowID: drawer.id, toWing: "   ", now: TestInstant.now)
        }
    }

    /// `Estate.reanchor` with a valid non-empty `toWing` must succeed —
    /// the empty-wing guard must not block legitimate wing moves.
    @Test("Estate.reanchor: non-empty toWing is accepted")
    func reanchorAcceptsNonEmptyWing() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)

        // Must not throw.
        try await estate.reanchor(rowID: drawer.id, toWing: "Personal", now: TestInstant.now)
    }

    // MARK: - Reanchor rejects an empty room or an empty UDC

    /// `Estate.reanchor` with `toRoom: ""` must throw. An empty room is the
    /// ContainerFingerprintStore wing-rollup sentinel and is excluded from
    /// roomLevelEntries, so a drawer reanchored to "" is hidden from pruned
    /// recall. The guard mirrors the capture-path room invariant.
    @Test("Estate.reanchor: empty toRoom is rejected with invalidContent")
    func reanchorRejectsEmptyRoom() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)

        await #expect(throws: LocusKitError.self) {
            try await estate.reanchor(rowID: drawer.id, toRoom: "", now: TestInstant.now)
        }
    }

    /// `Estate.reanchor` with an empty `toLattice.udcCode` must throw —
    /// spec I-5 requires a non-empty lattice anchor.
    @Test("Estate.reanchor: empty toLattice.udcCode is rejected with invalidContent")
    func reanchorRejectsEmptyUDC() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)

        await #expect(throws: LocusKitError.self) {
            try await estate.reanchor(
                rowID: drawer.id, toLattice: LatticeAnchor(udcCode: ""), now: TestInstant.now)
        }
    }
}
