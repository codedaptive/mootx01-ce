// LensToolsTests+GraphAndRecallLenses.swift: graph, recall, refusal, comparison and cohesion lenses dispatched by name.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension LensToolsTests {

    // MARK: - Graph lenses

    /// `moot_lens_keystones` dispatches through `ToolDispatcher` to the
    /// production `AriaV2GeniusLocusLensLowerAuthority` (routed via
    /// `AriaV2LensLower.supported`) and ranks the
    /// hub drawer first by eigenvalue centrality. v2 carries the ranked
    /// result in `structuredContent.data.keystones`, not in rendered text.
    @Test func keystonesDispatchRanksTheHub() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ks"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        for spoke in ["s1", "s2", "s3"] {
            try await addTunnel(kit, handle, wing: "study", src: "hub", tgt: spoke)
        }

        let result = try await dispatcher.dispatch(
            name: "moot_lens_keystones",
            arguments: .object(["wing": .string("study")]))

        let body = try data(result)
        let keystones = try #require(body["keystones"]?.arrayValue)
        let firstID = try #require(keystones.first?.objectValue?["id"]?.stringValue)
        #expect(firstID == "hub", "the hub must rank first by centrality")
    }

    /// `moot_lens_successors` ranks outgoing-tunnel targets by frequency.
    /// v2's `anchor_memory_id` argument is UUID-typed (a free-form `anchorID`
    /// is not admitted by the AriaV2ArgumentDecoder schema), so
    /// the anchor tunnels are seeded from a UUID rather than the literal
    /// string "anchor".
    @Test func tunnelSuccessorDispatchRanksByFrequency() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ts"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let anchorID = UUID().uuidString.lowercased()
        try await addTunnel(kit, handle, wing: "study", src: anchorID, tgt: "X")
        try await addTunnel(kit, handle, wing: "study", src: anchorID, tgt: "X")
        try await addTunnel(kit, handle, wing: "study", src: anchorID, tgt: "Y")

        let result = try await dispatcher.dispatch(
            name: "moot_lens_successors",
            arguments: .object([
                "wing": .string("study"), "anchor_memory_id": .string(anchorID),
            ]))

        let body = try data(result)
        let successors = try #require(body["successors"]?.arrayValue)
        #expect(successors.count == 2, "two distinct successor targets")
        #expect(successors.first?.objectValue?["id"]?.stringValue == "x")
        #expect(successors.first?.objectValue?["weight"]?.integerValue == 2)
        #expect(successors.last?.objectValue?["id"]?.stringValue == "y")
        #expect(successors.last?.objectValue?["weight"]?.integerValue == 1)
    }

    // MARK: - Recall lens

    /// `moot_lens_trust_synthesis` dispatches through the production
    /// `AriaV2GeniusLocusLensLowerAuthority` and ranks captured drawers.
    /// v2's `lensTrustSynthesis` schema (AriaV2RecallLensRequest+Schemas.swift) admits only
    /// `limit` and no `filter`, so this dispatches with no arguments and asserts
    /// against the caller's default authorization frame.
    @Test func trustGroundedSynthesisDispatchReturnsRanking() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "tr"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let first = try await capture(kit, handle, content: "first memory", room: "study")
        let second = try await capture(kit, handle, content: "second memory", room: "study")

        let result = try await dispatcher.dispatch(
            name: "moot_lens_trust_synthesis",
            arguments: .object([:]))

        let body = try data(result)
        // rankedIDs is an array of objects {id, subject?, bestSpan?, eventTime?}.
        let rankedIDs = try #require(body["rankedIDs"]?.arrayValue)
            .compactMap { $0.objectValue?["id"]?.stringValue }
        #expect(Set(rankedIDs) == Set([first.lowercased(), second.lowercased()]),
                "both captured drawers must be trust-ranked")
        let summary = try #require(body["context"]?.objectValue?["summary"]?.stringValue)
        #expect(!summary.isEmpty, "trust context summary must be present")
    }

    // MARK: - Lens refusal face

    /// `moot_lens_partial_cue` refuses when the anchor is not in the
    /// recalled set. v2's `anchor_memory_id` is UUID-typed (a free-form
    /// string such as "no-such-id" is not admitted), so this uses a well-formed
    /// UUID that names no captured drawer — `PartialCueRecall.run` throws
    /// `AnchorNotInRecalledSetError`, which the dispatcher's v2 catch-all
    /// (`operation_failed`, ToolDispatcher+ExecuteV2Core.swift) turns into an `isError:true` result.
    @Test func partialCueRecallUnknownAnchorIsToolError() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "pc"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        _ = try await capture(kit, handle, content: "only memory", room: "study")

        let result = try await dispatcher.dispatch(
            name: "moot_lens_partial_cue",
            arguments: .object(["anchor_memory_id": .string(UUID().uuidString)]))

        // A lens-level refusal: isError true, call id preserved.
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == true)
    }

    // MARK: - Comparison lens (two estates via comparison_estate_id)

    /// `moot_lens_divergence` resolves `comparison_estate_id` from the estates
    /// registered with the dispatcher (`ToolDispatcher.registering(_:)`), and
    /// reports one drawer per side as structured
    /// `{aCount, bCount, divergence}`.
    @Test func estateDivergenceDispatchRoutesSecondEstate() async throws {
        let kit = GeniusLocusKit()
        let handleA = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "eda"))
        let handleB = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "edb"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handleA)
            .registering(handleB)
        _ = try await capture(kit, handleA, content: "alpha", room: "philosophy")
        _ = try await capture(kit, handleB, content: "beta", room: "cooking")

        let result = try await dispatcher.dispatch(
            name: "moot_lens_divergence",
            arguments: .object([
                "comparison_estate_id": .string(handleB.estateUUID.uuidString),
            ]))

        let body = try data(result)
        #expect(body["aCount"]?.integerValue == 1)
        #expect(body["bCount"]?.integerValue == 1)
        #expect(body["divergence"]?.objectValue?["jensenShannon"] != nil)
    }

    // MARK: - Cohesion lens (content-outlier detector)

    /// `moot_lens_cohesion` dispatches to the content-cohesion outlier
    /// algorithm. v2 carries the result as structured
    /// `{"considered": Int, "outliers": [String]}` (AriaV2LensLower.swift
    /// case `.lensCohesion`), so this pins those field names.
    @Test func cohesionLensDispatchReturnsCohesionHeader() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "coh-1"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        // One drawer is enough for dispatch to complete (empty set returns empty outliers).
        _ = try await capture(kit, handle, content: "swift is a compiled language", room: "tech")

        let result = try await dispatcher.dispatch(
            name: "moot_lens_cohesion",
            arguments: .object([:]))

        let body = try data(result)
        #expect(body["considered"]?.integerValue == 1)
        #expect(body["outliers"]?.arrayValue?.isEmpty == true)
    }
}
