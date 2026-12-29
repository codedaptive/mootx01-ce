// CrossEstateFederationTests+ContentLevel.swift
// CrossEstateFederationTests: tests 7-9 and the unnumbered withheld-count test (four tests), contentLevel sensitivity enforcement (suite declared in CrossEstateFederationTests.swift).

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
    /// Capture a drawer with the given sensitivity tier set at creation time.
    /// Uses `LocusKit.CaptureFrame.sensitivity` directly so the stored
    /// `adjectiveBitmap` reflects the requested tier from the first write;
    /// no post-hoc mutation is needed.
    private func captureWithSensitivity(
        into handle: EstateHandle,
        tag: String,
        sensitivity: AdjectiveSensitivity,
        kit: GeniusLocusKit
    ) async throws -> Drawer {
        let estate = try await kit.estate(for: handle)
        return try await estate.capture(CaptureFrame(
            content: "content-\(tag)",
            channel: .typed,
            room: "room-\(tag)",
            latticeAnchor: .udc("004"),
            addedBy: "test",
            embeddingModelID: "model-v1",
            sensitivity: sensitivity
        ), now: Self.captureNow)
    }

    /// Recall frame that admits ALL sensitivity tiers (normal through secret)
    /// plus unconfirmed drawers. The default `BitmapEvaluator` sensitivity
    /// ceiling is `.elevated`; supplying `.sensitivityAtMost(.secret)` overrides
    /// that default so the contentLevel enforcement tests can verify GLK is
    /// the sole gating mechanism, independent of the recall-frame ceiling.
    private var allSensitivityFrame: RecallFrame {
        RecallFrame(filterChain: [.unconfirmed, .sensitivityAtMost(.secret)])
    }

    // MARK: - 7. contentLevel=0 excludes elevated-sensitivity drawers (GRANT_BOUNDARY_001)

    /// A grant with `contentLevel: 0` (default) exposes only normal-sensitivity
    /// drawers. Elevated drawers captured in the source estate are excluded from
    /// the federated result. This test verifies GLK is the primary enforcer —
    /// ARIA is not involved; `federatedRecall` is called directly.
    @Test
    func contentLevelZeroExcludesElevatedSensitivityDrawers() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fed-cl-zero")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        // contentLevel: 0 (default) — only normal-sensitivity rows should pass.
        _ = try await kit.issueGrant(hB, grantOptions(to: hA, contentLevel: 0), now: Self.captureNow)

        // Capture one normal drawer and one elevated drawer in source estate B.
        // Sensitivity is set at capture time via CaptureFrame.sensitivity so
        // the stored adjectiveBitmap reflects the tier from the first write.
        let dNormal   = try await captureWithSensitivity(into: hB, tag: "cl-normal",   sensitivity: .normal,   kit: kit)
        let dElevated = try await captureWithSensitivity(into: hB, tag: "cl-elevated", sensitivity: .elevated, kit: kit)

        // allSensitivityFrame overrides BitmapEvaluator's default
        // `.sensitivityAtMost(.elevated)` ceiling so the GLK contentLevel
        // gate is the sole filter under test. Without this override, the
        // recall itself would exclude restricted drawers before GLK can act.
        let result = try await kit.federatedRecall(allSensitivityFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        let ids = result.drawers.map(\.id)

        #expect(ids.contains(dNormal.id),
            "contentLevel=0 must include normal-sensitivity rows (rawValue=0 ≤ 0)")
        #expect(!ids.contains(dElevated.id),
            "contentLevel=0 must exclude elevated-sensitivity rows (rawValue=16 > 0)")
    }

    // MARK: - 8. contentLevel=16 admits elevated, excludes restricted (GRANT_BOUNDARY_001)

    /// A grant with `contentLevel: 16` admits normal and elevated drawers but
    /// excludes restricted and secret rows. This verifies the filter is
    /// threshold-based, not binary.
    @Test
    func contentLevelSixteenAdmitsElevatedExcludesRestricted() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fed-cl-sixteen")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        // contentLevel: 16 — normal (0) and elevated (16) pass; restricted (32) blocked.
        _ = try await kit.issueGrant(hB, grantOptions(to: hA, contentLevel: 16), now: Self.captureNow)

        let dNormal   = try await captureWithSensitivity(into: hB, tag: "cl16-normal",     sensitivity: .normal,     kit: kit)
        let dElevated = try await captureWithSensitivity(into: hB, tag: "cl16-elevated",   sensitivity: .elevated,   kit: kit)
        let dRestrict = try await captureWithSensitivity(into: hB, tag: "cl16-restricted", sensitivity: .restricted, kit: kit)

        let result = try await kit.federatedRecall(allSensitivityFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        let ids = result.drawers.map(\.id)

        #expect(ids.contains(dNormal.id),
            "contentLevel=16 must include normal rows (rawValue=0 ≤ 16)")
        #expect(ids.contains(dElevated.id),
            "contentLevel=16 must include elevated rows (rawValue=16 ≤ 16)")
        #expect(!ids.contains(dRestrict.id),
            "contentLevel=16 must exclude restricted rows (rawValue=32 > 16)")
    }

    @Test
    func federatedWithheldCountIncludesOnlyGrantAuthorizedCandidates() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fed-withheld")
        let requester = try await openEstate(in: kit, owner: owner)
        let source = try await openEstate(in: kit, owner: owner)
        _ = try await kit.issueGrant(source, grantOptions(to: requester, contentLevel: 48), now: Self.captureNow)

        let normal = try await captureWithSensitivity(
            into: source, tag: "withheld-normal", sensitivity: .normal, kit: kit)
        let restricted = try await captureWithSensitivity(
            into: source, tag: "withheld-restricted", sensitivity: .restricted, kit: kit)

        let result = try await kit.federatedRecall(
            unconfirmedFrame, from: source, requestedBy: requester, now: Self.captureNow)
        #expect(result.drawers.map(\.id).contains(normal.id))
        #expect(!result.drawers.map(\.id).contains(restricted.id))
        #expect(result.withheldBySensitivity == 1,
            "only the authorized source's restricted primary row is counted")
    }

    // MARK: - 9. Unrestricted grant (contentLevel=48) admits all sensitivities (GRANT_BOUNDARY_001)

    /// A grant with `contentLevel: 48` (secret tier, the maximum) admits drawers
    /// at all four sensitivity tiers. This verifies that the filter does not
    /// over-exclude when the grant explicitly unlocks all content.
    @Test
    func contentLevelFortyEightAdmitsAllSensitivities() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fed-cl-max")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        // contentLevel: 48 — all four tiers pass (AdjectiveSensitivity.secret.rawValue == 48).
        _ = try await kit.issueGrant(hB, grantOptions(to: hA, contentLevel: 48), now: Self.captureNow)

        let dNormal   = try await captureWithSensitivity(into: hB, tag: "clmax-normal",     sensitivity: .normal,     kit: kit)
        let dElevated = try await captureWithSensitivity(into: hB, tag: "clmax-elevated",   sensitivity: .elevated,   kit: kit)
        let dRestrict = try await captureWithSensitivity(into: hB, tag: "clmax-restricted", sensitivity: .restricted, kit: kit)
        let dSecret   = try await captureWithSensitivity(into: hB, tag: "clmax-secret",     sensitivity: .secret,     kit: kit)

        let result = try await kit.federatedRecall(allSensitivityFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        let ids = result.drawers.map(\.id)

        #expect(ids.contains(dNormal.id),
            "contentLevel=48 must include normal rows (rawValue=0 ≤ 48)")
        #expect(ids.contains(dElevated.id),
            "contentLevel=48 must include elevated rows (rawValue=16 ≤ 48)")
        #expect(ids.contains(dRestrict.id),
            "contentLevel=48 must include restricted rows (rawValue=32 ≤ 48)")
        #expect(ids.contains(dSecret.id),
            "contentLevel=48 must include secret rows (rawValue=48 ≤ 48)")
    }
}
