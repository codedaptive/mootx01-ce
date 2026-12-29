// AriaV2LensDispatchCoverageTests+ComparisonEstates.swift: comparison lenses resolve comparison_estate_id only from registered peers.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

extension AriaV2LensDispatchCoverageTests {
    // MARK: - Comparison estate resolution

    /// Opens a second in-memory estate in `kit` without registering it anywhere.
    private func openPeer(in kit: GeniusLocusKit) async throws -> EstateHandle {
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-lens-dispatch-coverage-peer")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        return try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
    }

    /// The structured operational-refusal code, nil when the result carries none.
    private func errorCode(_ result: JSONValue) -> String? {
        result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]?.stringValue
    }

    @Test("moot_lens_overlap compares a peer registered with the dispatcher")
    func overlapComparesRegisteredPeer() async throws {
        let kit = GeniusLocusKit()
        let base = try await makeDispatcher(kit: kit)
        let peer = try await openPeer(in: kit)
        let d = base.registering(peer)
        let result = try await d.dispatch(
            name: "moot_lens_overlap",
            arguments: .object(["comparison_estate_id": .string(peer.estateUUID.uuidString)]))
        #expect(!isError(result), "a registered peer must be comparable; got: \(result)")
        #expect(tool(result) == "moot_lens_overlap")
        #expect(data(result)["overlap"] != nil, "overlap reading must be present; got: \(data(result))")
        #expect(data(result)["aSufficient"] != nil)
        #expect(data(result)["bSufficient"] != nil)
    }

    @Test("moot_lens_divergence compares a peer registered with the dispatcher")
    func divergenceComparesRegisteredPeer() async throws {
        let kit = GeniusLocusKit()
        let base = try await makeDispatcher(kit: kit)
        let peer = try await openPeer(in: kit)
        let d = base.registering(peer)
        let result = try await d.dispatch(
            name: "moot_lens_divergence",
            arguments: .object(["comparison_estate_id": .string(peer.estateUUID.uuidString)]))
        #expect(!isError(result), "a registered peer must be comparable; got: \(result)")
        #expect(tool(result) == "moot_lens_divergence")
        #expect(data(result)["aCount"] != nil, "divergence reading must be present; got: \(data(result))")
        #expect(data(result)["bCount"] != nil)
        #expect(data(result)["divergence"] != nil)
    }

    @Test("comparison lenses refuse an open but unregistered estate as lens_unavailable",
          arguments: ["moot_lens_overlap", "moot_lens_divergence"])
    func comparisonRefusesUnregisteredOpenEstate(toolName: String) async throws {
        let kit = GeniusLocusKit()
        let d = try await makeDispatcher(kit: kit)
        // Open in the same kit but never passed to registering(_:): the shape of
        // a resident mount, which the dispatcher does not know about.
        let unregistered = try await openPeer(in: kit)
        let result = try await d.dispatch(
            name: toolName,
            arguments: .object(["comparison_estate_id": .string(unregistered.estateUUID.uuidString)]))
        #expect(isError(result), "an unregistered estate must be refused; got: \(result)")
        #expect(errorCode(result) == "lens_unavailable",
                "refusal must carry lens_unavailable; got: \(String(describing: errorCode(result)))")
    }

    @Test("comparison lenses refuse an id no estate carries as lens_unavailable",
          arguments: ["moot_lens_overlap", "moot_lens_divergence"])
    func comparisonRefusesUnknownId(toolName: String) async throws {
        let d = try await makeDispatcher()
        let result = try await d.dispatch(
            name: toolName,
            arguments: .object(["comparison_estate_id": .string("33333333-3333-4333-8333-333333333333")]))
        #expect(isError(result), "an unknown id must be refused; got: \(result)")
        #expect(errorCode(result) == "lens_unavailable",
                "refusal must carry lens_unavailable; got: \(String(describing: errorCode(result)))")
    }

    @Test("comparison lenses refuse the serving estate's own id as lens_unavailable",
          arguments: ["moot_lens_overlap", "moot_lens_divergence"])
    func comparisonRefusesServingEstate(toolName: String) async throws {
        let d = try await makeDispatcher()
        let result = try await d.dispatch(
            name: toolName,
            arguments: .object(["comparison_estate_id": .string(d.handle.estateUUID.uuidString)]))
        #expect(isError(result), "the serving estate must not be compared with itself; got: \(result)")
        #expect(errorCode(result) == "lens_unavailable",
                "refusal must carry lens_unavailable; got: \(String(describing: errorCode(result)))")
    }
}
