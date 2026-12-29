// CrossEstateFederationTests+Scope.swift
// CrossEstateFederationTests: tests 10-14, grant scope subtree enforcement (suite declared in CrossEstateFederationTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
// @testable import LocusKit grants access to Estate internals needed
// for scope-filter tests (e.g. Estate.capture with wing targeting).
@testable import LocusKit

extension CrossEstateFederationTests {
    // MARK: - GRANT-SCOPE-P1 — scope subtree enforcement (tests 10–14)

    // MARK: - Scope helpers

    /// Grant options with an explicit scope. Unlike `grantOptions(to:lifetime:contentLevel:)`,
    /// which hardcodes `.wholeEstate`, this helper accepts any GrantScope so the scope
    /// enforcement tests can issue narrowed grants without reusing the whole-estate helper.
    private func scopedGrantOptions(
        to grantee: EstateHandle,
        scope: GrantScope
    ) -> GrantOptions {
        GrantOptions(
            granteeEstateID: grantee.estateUUID,
            scope: scope,
            custodyMode: .mediated,
            lifetime: .permanent,
            contentLevel: 0
        )
    }

    /// Capture a drawer into a specific wing/room via the Estate.capture
    /// verb, which resolves wing/room names to node IDs through
    /// NodeStore's create-on-demand resolution.
    private func captureWithAttributes(
        into handle: EstateHandle,
        wing: String,
        room: String,
        udcCode: String,
        tag: String,
        kit: GeniusLocusKit
    ) async throws -> Drawer {
        let locusEstate = try await kit.estate(for: handle)
        let frame = CaptureFrame(
            content: "content-\(tag)",
            channel: .typed,
            room: room,
            latticeAnchor: .udc(udcCode),
            addedBy: "test",
            embeddingModelID: "model-v1",
            wing: wing
        )
        return try await locusEstate.capture(frame, now: Self.captureNow)
    }

    // MARK: - 10. .wing scope narrows to the granted wing (GRANT-SCOPE-P1)

    /// A grant with `.wing(defaultWingName)` returns only drawers whose
    /// `wing` matches the default wing name. A drawer injected into a different
    /// wing via `captureWithAttributes` is excluded. Tests that the wing
    /// filter is both inclusive (matching drawers pass) and exclusive
    /// (non-matching drawers are dropped).
    ///
    /// `defaultWing` now returns the constant `defaultWingName`
    /// ("Agentic Memory") for all estates regardless of owner — the grant
    /// scope must use the same constant.
    @Test
    func scopeWingNarrowsToGrantedWing() async throws {
        let kit = GeniusLocusKit()
        let srcOwner = OwnerCredentials(ownerIdentifier: "scope-wing")
        let reqOwner = OwnerCredentials(ownerIdentifier: "scope-wing-req")
        let hB = try await openEstate(in: kit, owner: srcOwner)
        let hA = try await openEstate(in: kit, owner: reqOwner)

        // Drawer in the default wing (via normal capture → defaultWing = defaultWingName).
        let dInWing = try await capture(into: hB, tag: "scope-wing-in", kit: kit)
        // Drawer injected directly into a different wing.
        let dOutWing = try await captureWithAttributes(
            into: hB, wing: "other-wing", room: "r", udcCode: "004",
            tag: "scope-wing-out", kit: kit)

        // Grant scoped to the default wing — all normal captures land here.
        _ = try await kit.issueGrant(hB, scopedGrantOptions(to: hA, scope: .wing(LocusKit.defaultWingName)), now: Self.captureNow)

        let result = try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        let ids = result.drawers.map(\.id)

        #expect(ids.contains(dInWing.id),
            "wing scope must include drawers in the default wing")
        #expect(!ids.contains(dOutWing.id),
            "wing scope must exclude drawers in other wings")
    }

    // MARK: - 11. .room scope narrows to the granted room (GRANT-SCOPE-P1)

    /// A grant with `.room("room-r1")` returns only drawers whose `room`
    /// field equals the granted room name. The capture helper sets
    /// `room: "room-\(tag)"`, so two captures with different tags land in
    /// different rooms — no DrawerStore injection required for this case.
    @Test
    func scopeRoomNarrowsToGrantedRoom() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "scope-room")
        let hB = try await openEstate(in: kit, owner: owner)
        let hA = try await openEstate(in: kit, owner: OwnerCredentials(ownerIdentifier: "scope-room-req"))

        // Two drawers in different rooms ("room-r1" and "room-r2").
        let dInRoom  = try await capture(into: hB, tag: "r1", kit: kit)
        let dOutRoom = try await capture(into: hB, tag: "r2", kit: kit)

        _ = try await kit.issueGrant(hB, scopedGrantOptions(to: hA, scope: .room("room-r1")), now: Self.captureNow)

        let result = try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        let ids = result.drawers.map(\.id)

        #expect(ids.contains(dInRoom.id),
            "room scope must include the drawer in the granted room")
        #expect(!ids.contains(dOutRoom.id),
            "room scope must exclude drawers in other rooms")
    }

    // MARK: - 12. .latticeSubtree scope narrows by udcCode prefix (GRANT-SCOPE-P1)

    /// A grant with `.latticeSubtree(udcCode: "500")` returns drawers whose
    /// `udcCode` equals "500" or starts with "500." and excludes those outside
    /// the subtree. The four drawers cover the exact root ("500"), two
    /// subtree members ("500.1", "500.2"), and two outside the subtree ("600",
    /// "5001"). The "5001" case is the dot-boundary guard: a bare hasPrefix
    /// would incorrectly admit it because "5001" starts with "500".
    @Test
    func scopeLatticeSubtreeNarrowsByPrefix() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "scope-lattice")
        let hB = try await openEstate(in: kit, owner: owner)
        let hA = try await openEstate(in: kit, owner: OwnerCredentials(ownerIdentifier: "scope-lattice-req"))

        let d500    = try await captureWithAttributes(
            into: hB, wing: "w", room: "r", udcCode: "500",   tag: "500",   kit: kit)
        let d500_1  = try await captureWithAttributes(
            into: hB, wing: "w", room: "r", udcCode: "500.1", tag: "500-1", kit: kit)
        let d500_2  = try await captureWithAttributes(
            into: hB, wing: "w", room: "r", udcCode: "500.2", tag: "500-2", kit: kit)
        let d600    = try await captureWithAttributes(
            into: hB, wing: "w", room: "r", udcCode: "600",   tag: "600",   kit: kit)
        // "5001" starts with "500" but is NOT in the "500" subtree.
        // The dot-boundary guard must exclude it.
        let d5001   = try await captureWithAttributes(
            into: hB, wing: "w", room: "r", udcCode: "5001",  tag: "5001",  kit: kit)

        _ = try await kit.issueGrant(
            hB, scopedGrantOptions(to: hA, scope: .latticeSubtree(udcCode: "500")), now: Self.captureNow)

        let result = try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        let ids = result.drawers.map(\.id)

        #expect(ids.contains(d500.id),
            "latticeSubtree scope must include the exact root code '500'")
        #expect(ids.contains(d500_1.id),
            "latticeSubtree scope must include '500.1' (child via dot boundary)")
        #expect(ids.contains(d500_2.id),
            "latticeSubtree scope must include '500.2' (child via dot boundary)")
        #expect(!ids.contains(d600.id),
            "latticeSubtree scope must exclude '600' (different subtree)")
        #expect(!ids.contains(d5001.id),
            "latticeSubtree scope must exclude '5001' (adjacent code, not a dot-child of '500')")
    }

    // MARK: - 13. .singleRow scope narrows to exactly one drawer (GRANT-SCOPE-P1)

    /// A grant with `.singleRow(uuid)` returns only the one drawer whose
    /// `id` (a UUID string) matches `uuid.uuidString`. All other drawers
    /// in the source estate are excluded.
    @Test
    func scopeSingleRowNarrowsToOneRow() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "scope-single")
        let hB = try await openEstate(in: kit, owner: owner)
        let hA = try await openEstate(in: kit, owner: OwnerCredentials(ownerIdentifier: "scope-single-req"))

        // Two drawers; IDs are UUID strings by default.
        let dTarget = try await capture(into: hB, tag: "single-target", kit: kit)
        let dOther  = try await capture(into: hB, tag: "single-other",  kit: kit)

        // Parse the target drawer's String id back to UUID for the grant.
        let targetUUID = try #require(
            UUID(uuidString: dTarget.id),
            "drawer id must be a valid UUID string")

        _ = try await kit.issueGrant(
            hB, scopedGrantOptions(to: hA, scope: .singleRow(targetUUID)), now: Self.captureNow)

        let result = try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        let ids = result.drawers.map(\.id)

        #expect(ids.contains(dTarget.id),
            "singleRow scope must include the drawer whose id matches the granted UUID")
        #expect(!ids.contains(dOther.id),
            "singleRow scope must exclude all other drawers")
        #expect(ids.count == 1,
            "singleRow scope must return exactly one drawer")
    }

    // MARK: - 14. .wholeEstate scope passes all drawers (GRANT-SCOPE-P1)

    /// A grant with `.wholeEstate` scope is a pass-through: the scope filter
    /// applies no narrowing and all content-level-permitted drawers are
    /// returned. This is the regression guard for the pass-through branch.
    @Test
    func scopeWholeEstatePassesAll() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "scope-whole")
        let hB = try await openEstate(in: kit, owner: owner)
        let hA = try await openEstate(in: kit, owner: OwnerCredentials(ownerIdentifier: "scope-whole-req"))

        let dA = try await capture(into: hB, tag: "whole-a", kit: kit)
        let dB = try await capture(into: hB, tag: "whole-b", kit: kit)

        // grantOptions defaults to .wholeEstate — pass-through scope.
        _ = try await kit.issueGrant(hB, grantOptions(to: hA), now: Self.captureNow)

        let result = try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        let ids = result.drawers.map(\.id)

        #expect(ids.contains(dA.id),
            "wholeEstate scope must return all drawers — regression guard for pass-through")
        #expect(ids.contains(dB.id),
            "wholeEstate scope must return all drawers — regression guard for pass-through")
    }
}
