// CrossEstateFederationTests+Grants.swift
// CrossEstateFederationTests: tests 1-6, grant validity, refusal, expiry, revocation, isolation and stale handles (suite declared in CrossEstateFederationTests.swift).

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
    // MARK: - 1. Positive — valid grant yields the source's drawer

    @Test
    func validGrantReturnsSourceDrawerAndAuthorizingGrant() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fed-positive")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        // B grants whole-estate read to A, then captures a drawer.
        let issued = try await kit.issueGrant(hB, grantOptions(to: hA), now: Self.captureNow)
        let dB = try await capture(into: hB, tag: "b", kit: kit)

        let result = try await kit.federatedRecall(
            unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow
        )

        #expect(result.drawers.map(\.id).contains(dB.id),
            "valid grant must return the source estate's captured drawer")
        #expect(result.grant.id == issued.grant.id,
            "result carries the authorizing grant as context")
        #expect(result.sourceHandle == hB)
        #expect(result.requesterHandle == hA)
    }

    // MARK: - 2. Negative — the A-versus-C refusal (I-23 §13)

    @Test
    func readOfUngrantedEstateRefusesNoActiveGrant() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fed-avc")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)
        let hC = try await openEstate(in: kit, owner: owner)

        // B grants to A only; C grants nothing. C captures content.
        _ = try await kit.issueGrant(hB, grantOptions(to: hA), now: Self.captureNow)
        _ = try await capture(into: hC, tag: "c", kit: kit)

        // A reading C is refused — A holds no grant from C.
        let thrown = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.federatedRecall(unconfirmedFrame, from: hC, requestedBy: hA, now: Self.captureNow)
        }
        if case .crossEstateReadRefused(let source, let requester, let reason)? = thrown {
            #expect(source == hC.estateUUID)
            #expect(requester == hA.estateUUID)
            #expect(reason == .noActiveGrant,
                "no C-to-A grant exists — refusal reason is noActiveGrant")
        } else {
            Issue.record("expected .crossEstateReadRefused, got \(String(describing: thrown))")
        }
    }

    // MARK: - 3. Expiry — refuses after expiry, succeeds before

    @Test
    func expiredGrantRefusesAfterExpirySucceedsBefore() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fed-expiry")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        let issuedAt = Date(timeIntervalSince1970: 1_000_000)
        let expiry = issuedAt.addingTimeInterval(60)  // one-minute lifetime
        _ = try await kit.issueGrant(
            hB,
            grantOptions(to: hA, lifetime: .until(expiry)),
            now: issuedAt
        )
        let dB = try await capture(into: hB, tag: "b-exp", kit: kit)

        // Before expiry: the read succeeds.
        let before = try await kit.federatedRecall(
            unconfirmedFrame, from: hB, requestedBy: hA,
            now: issuedAt.addingTimeInterval(30)
        )
        #expect(before.drawers.map(\.id).contains(dB.id),
            "read before expiry returns the source's drawer")

        // After expiry: the read refuses with .grantExpired.
        let thrown = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.federatedRecall(
                unconfirmedFrame, from: hB, requestedBy: hA,
                now: expiry.addingTimeInterval(1)
            )
        }
        if case .crossEstateReadRefused(_, _, let reason)? = thrown {
            #expect(reason == .grantExpired,
                "a matching grant exists but its lifetime elapsed")
        } else {
            Issue.record("expected .crossEstateReadRefused, got \(String(describing: thrown))")
        }
    }

    // MARK: - 4. Revocation — refuses after revoke

    @Test
    func revokedGrantRefusesRead() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fed-revoke")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        let issued = try await kit.issueGrant(hB, grantOptions(to: hA), now: Self.captureNow)
        _ = try await capture(into: hB, tag: "b-rev", kit: kit)

        // Sanity: the read works while the grant is active.
        _ = try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)

        // Revoke, then the read refuses. A revoked grant is dropped from
        // GrantStore.active(), so the gate sees no active grant.
        try await kit.revokeGrant(hB, grantID: issued.grant.id, now: Self.captureNow)
        let thrown = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        }
        if case .crossEstateReadRefused(_, _, let reason)? = thrown {
            #expect(reason == .noActiveGrant,
                "revocation removes the grant from active() — refusal is noActiveGrant")
        } else {
            Issue.record("expected .crossEstateReadRefused, got \(String(describing: thrown))")
        }
    }

    // MARK: - 5. Isolation — only the source's rows, never the requester's

    @Test
    func federatedReadReturnsOnlySourceRows() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fed-isolation")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        // A captures its own drawer; B grants to A and captures its own.
        let dA = try await capture(into: hA, tag: "a-own", kit: kit)
        _ = try await kit.issueGrant(hB, grantOptions(to: hA), now: Self.captureNow)
        let dB = try await capture(into: hB, tag: "b-own", kit: kit)

        let result = try await kit.federatedRecall(
            unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow
        )
        let ids = result.drawers.map(\.id)
        #expect(ids.contains(dB.id),
            "result contains the source estate's row")
        #expect(!ids.contains(dA.id),
            "result must never contain the requester's own row (storage isolation)")
    }

    // MARK: - 6. Stale handle — fail-closed on a closed estate

    @Test
    func staleSourceHandleThrowsEstateNotOpen() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fed-stale")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)
        try await kit.close(hB)  // hB is now stale

        let thrown = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        }
        if case .estateNotOpen(let uuid)? = thrown {
            #expect(uuid == hB.estateUUID)
        } else {
            Issue.record("expected .estateNotOpen, got \(String(describing: thrown))")
        }
    }
}
