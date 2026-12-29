// DrawerIDLookupSharedTests+GuardFailure.swift

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerIDLookupSharedTests {

    // MARK: - 20. Guard failure never selects another copy

    /// A guard that fails on the exact copy writes nothing, and never falls through to the other copy.
    /// A control proves the other copy alone passes the same guard.
    @Test("guard_failure_does_not_select_another_uuid_copy", arguments: backends)
    func guard_failure_does_not_select_another_uuid_copy(_ backend: String) async throws {
        for writer in LookupGuardWriter.allCases {
            let h = try await lookupHarness(backend)
            try await activateLookupRecipe(h.base)
            try await plantLookupDrawer(h, id: vectorUpper, content: "exact copy",
                                        tombstonedAt: writer == .casLiveness ? lookupEpoch : nil)
            try await plantLookupDrawer(h, id: vectorLower, content: lookupExpected)
            let exactBefore = try await lookupRows(h.base, "drawers", "id", [vectorUpper])
            let otherBefore = try await lookupRows(h.base, "drawers", "id", [vectorLower])
            let result = try await writer.run(h.store, vectorUpper)
            #expect((result ?? 0) == 0, "\(backend) \(writer): the failing exact copy writes nothing")
            #expect(try await lookupRows(h.base, "drawers", "id", [vectorUpper]) == exactBefore,
                    "\(backend) \(writer): the exact copy is unchanged")
            #expect(try await lookupRows(h.base, "drawers", "id", [vectorLower]) == otherBefore,
                    "\(backend) \(writer): the other copy is not written")

            let control = try await lookupHarness(backend)
            try await activateLookupRecipe(control.base)
            try await plantLookupDrawer(control, id: vectorLower, content: lookupExpected)
            let passes = try await writer.run(control.store, vectorLower)
            #expect(passes == 1, "\(backend) \(writer): control, the other copy alone passes the guard")
        }
    }

    /// Publication refuses a failing exact copy without publishing, writing the other copy, or invoking
    /// the acceptance callback. Both the plain and the derivation-context variants are checked.
    @Test("publication_guard_does_not_select_another_uuid_copy", arguments: backends)
    func publication_guard_does_not_select_another_uuid_copy(_ backend: String) async throws {
        for derivation in [false, true] {
            let h = try await lookupHarness(backend)
            try await activateLookupRecipe(h.base)
            try await plantLookupDrawer(h, id: vectorUpper, content: "exact copy")
            try await plantLookupDrawer(h, id: vectorLower, content: lookupExpected)
            let exactBefore = try await lookupRows(h.base, "drawers", "id", [vectorUpper])
            let otherBefore = try await lookupRows(h.base, "drawers", "id", [vectorLower])
            let result = try await publishLookupFacts(h.store, sourceID: vectorUpper, derivation: derivation,
                                                      callbackRecords: true)
            #expect(result == nil, "\(backend) derivation \(derivation): the failing exact copy is refused")
            #expect(try await lookupRows(h.base, "drawers", "id", [vectorUpper]) == exactBefore,
                    "\(backend) derivation \(derivation): the exact copy is unchanged")
            #expect(try await lookupRows(h.base, "drawers", "id", [vectorLower]) == otherBefore,
                    "\(backend) derivation \(derivation): the other copy is not published or marked")

            let control = try await lookupHarness(backend)
            try await activateLookupRecipe(control.base)
            try await plantLookupDrawer(control, id: vectorLower, content: lookupExpected)
            let passes = try await publishLookupFacts(control.store, sourceID: vectorLower, derivation: derivation,
                                                      callbackRecords: false)
            #expect(passes != nil, "\(backend) derivation \(derivation): control, the other copy alone publishes")
        }
    }
}

/// The recipe every guard fixture activates.
private let lookupRecipe = "lookup-recipe-v1"
/// The content the guard fixtures expect: the other copy holds it, the exact copy does not.
private let lookupExpected = "expected content"

/// Registers and activates the fixture recipe, as the extraction duty's fixture does.
private func activateLookupRecipe(_ base: any Storage) async throws {
    let registry = FactExtractorModelStore(storage: base)
    try await registry.upsert(FactExtractorModelRow(
        recipeID: lookupRecipe, providerID: "test-provider", modelID: "test-model", modelVersion: "r1",
        schemaVersion: "kgfact-extraction-v1", extractorKind: "closure",
        maximumInputCharacters: 16_384, maximumFactsPerSource: 16))
    _ = try await registry.activate(recipeID: lookupRecipe)
}

/// The writers that test a guard on the one physical copy they select.
private enum LookupGuardWriter: CaseIterable {
    case casContent, casLiveness, rejected, settled

    /// Runs the writer on `id` against `lookupExpected`; nil is a refusal by the rejected or settled guard.
    func run(_ store: DrawerStore, _ id: String) async throws -> Int? {
        switch self {
        case .casContent, .casLiveness:
            return try await store.setFactsExtracted(drawerId: id, ifContentMatches: lookupExpected, now: lookupEpoch)
        case .rejected:
            return try await store.markFactExtractionRejected(
                sourceID: id, expectedContent: lookupExpected, recipeID: lookupRecipe, now: lookupEpoch)
        case .settled:
            return try await store.markFactExtractionSettled(
                sourceID: id, expectedContent: lookupExpected, recipeID: lookupRecipe, now: lookupEpoch)
        }
    }
}

/// Publishes no facts for `sourceID` against `lookupExpected`, plain or with a derivation context.
/// `callbackRecords` makes an invoked acceptance callback an issue; the control passes it silently.
private func publishLookupFacts(
    _ store: DrawerStore, sourceID: String, derivation: Bool, callbackRecords: Bool
) async throws -> Int? {
    let context = derivation ? FactDerivationPublicationContext(
        resultID: "lookup-result", workKeyDigest: "lookup-work", sourceRevisionDigest: "lookup-revision",
        expectedContentKind: ContentKind.prose.rawValue) : nil
    let acceptance: FactDerivationAcceptanceWriter = { _, _ in
        if callbackRecords { Issue.record("the acceptance callback ran for a guard failure") }
        return .publish
    }
    return try await store.publishExtractedFacts(
        sourceID: sourceID, expectedContent: lookupExpected, recipeID: lookupRecipe,
        facts: [], now: lookupEpoch, derivation: context,
        acceptDerivation: derivation ? acceptance : nil)
}
