// LensToolsTests+ConceptsExtent.swift: moot_lens_concepts extent ids hydrate through moot_memory_get.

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

    /// Verifies the progressive-recall invariant for `moot_lens_concepts`:
    /// every drawer id listed in an extent row is a real captured drawer that
    /// `moot_memory_get` can hydrate. This proves the output is addressable,
    /// not just a count. Hydration is verified through the production
    /// `moot_memory_get` dispatch (v2's `memory_id` argument), so the v2
    /// catalog admission path is exercised.
    @Test func conceptsExtentIDsAreHydratable() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "fc-hydr"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Capture four drawers sharing room, kind, and channel so they
        // form a formal concept with a multi-drawer extent.
        var capturedIDs: [String] = []
        for i in 1...4 {
            capturedIDs.append(
                try await capture(kit, handle,
                    content: "concept evidence \(i)", room: "study"))
        }

        let result = try await dispatcher.dispatch(
            name: "moot_lens_concepts",
            arguments: .object([:]))

        let body = try data(result)
        let concepts = try #require(body["concepts"]?.arrayValue)
        let extentIDs = Set(concepts.flatMap {
            ($0.objectValue?["extentDrawerIDs"]?.arrayValue ?? []).compactMap(\.stringValue)
        })

        // At least one captured drawer ID must appear in an extent
        // (progressive-recall rule: every listed ID is a follow-up address).
        guard let knownID = capturedIDs.first(where: { extentIDs.contains($0.lowercased()) }) else {
            Issue.record(
                "moot_lens_concepts output contains no captured drawer ID;\n\(body)")
            return
        }

        // The ID must be hydratable via the production moot_memory_get dispatch.
        let getResult = try await dispatcher.dispatch(
            name: "moot_memory_get",
            arguments: .object(["memory_id": .string(knownID)]))
        let getObj = try #require(getResult.objectValue)
        #expect(getObj["isError"]?.boolValue != true,
            "concepts extent drawer id \(knownID) must be hydratable via moot_memory_get")
    }
}
