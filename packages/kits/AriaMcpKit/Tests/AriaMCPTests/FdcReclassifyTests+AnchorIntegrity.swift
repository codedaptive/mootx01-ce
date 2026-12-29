// FdcReclassifyTests+AnchorIntegrity.swift: apply keeps facets and secondary QIDs, and the parallel classify is deterministic and matches the serial anchors.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension FdcReclassifyTests {

    // Apply must repair only the primary udcCode/wikidataQID and carry
    // udcFacets + wikidataQidsSecondary forward unchanged. Rebuilding the
    // replacement `LatticeAnchor` from the two primary fields alone would
    // default facets/secondary QIDs to nil and wipe any enrichment a human
    // or the enrichment daemon had attached.
    @Test func applyRepairsPrimaryCodeButRetainsFacetsAndSecondaryQIDs() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()
        let id = try await capture(
            kit,
            handle,
            content: "git update-index --refresh && rm .git/index.lock",
            code: "362.4",
            qid: "Q12131",
            facets: "004, 621",
            secondaryQIDs: "Q999, Q1000")

        let result = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object(["apply": .bool(true)])
        )
        let d = try data(result)
        #expect(d["applied"] == nil)
        #expect(d["updated"] == .integer(1))

        let drawer = try await storedDrawer(kit, handle, id: id)
        #expect(drawer.udcCode == "000")
        #expect(drawer.udcFacets == "004, 621")
        #expect(drawer.wikidataQidsSecondary == "Q999, Q1000")
    }

    // The classify pass runs across all cores while the audited write stays
    // serial and in scan order. Byte-identical proof for "parallelize a
    // deterministic pure classify + apply in a fixed order":
    //
    //  (1) Invariance — repeated dry-runs over the same estate must produce
    //      identical structured data. The batch is heterogeneous (two distinct
    //      classify outcomes) and large enough to OVERFLOW the 25-entry
    //      `changes:` cap, so the ORDER of the emitted change list is
    //      observable in the data; a racing write or an order-dependent
    //      classify would perturb the change-list order or the counters across
    //      runs. Dry-run does not mutate, so identical inputs must give
    //      identical output every time.
    //
    //  (2) Golden values — a fresh estate applied through the parallel path
    //      must store the SAME anchor each content classifies to serially:
    //      the git-command drawers resolve to the `000` sentinel and the
    //      biology-prose drawers resolve to a real subject code (neither the
    //      sentinel nor the stale `362.4`). This ties the parallel classify to
    //      the known-correct per-content classifications the other tests pin.
    @Test func parallelClassifyIsDeterministicAndMatchesSerialAnchors() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()

        // 20 drawers whose content classifies to the `000` sentinel and 10
        // whose content classifies to a real subject code — a heterogeneous
        // classify workload that saturates the worker pool. All carry a stale
        // `362.4` anchor, so mode=all makes every one a candidate change (30
        // candidates > the 25-example cap ⇒ the change-list order is exercised).
        var sentinelIDs: [String] = []
        var subjectIDs: [String] = []
        for _ in 0..<20 {
            sentinelIDs.append(try await capture(
                kit, handle,
                content: "git update-index --refresh && rm .git/index.lock",
                code: "362.4", qid: "Q12131"))
        }
        for _ in 0..<10 {
            subjectIDs.append(try await capture(
                kit, handle,
                content: "Biology is the scientific study of life and living organisms " +
                    "including their physical structure chemical processes molecular " +
                    "interactions physiological mechanisms and evolution",
                code: "362.4"))
        }

        func dryRunAll() async throws -> [String: JSONValue] {
            try data(try await dispatcher.dispatch(
                name: "moot_reclassify_fdc",
                arguments: .object(["mode": .string("all")])))
        }

        // (1) Invariance across repeated parallel runs: structured data must be
        //     identical every time, including the capped 25-entry change list order.
        let first = try await dryRunAll()
        #expect(first["scanned"] == .integer(30))
        #expect(first["candidates"] == .integer(30))
        #expect(first["would_update"] == .integer(30))
        #expect(first["changes"]?.arrayValue?.count == 25) // capped at 25
        #expect(first["changes_omitted"] == .integer(5))   // 30 candidates − 25 examples
        for _ in 0..<4 {
            #expect(try await dryRunAll() == first)
        }

        // (2) Golden values — apply through the parallel path, then read back.
        let applied = try data(try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object(["apply": .bool(true), "mode": .string("all")])))
        #expect(applied["updated"] == .integer(30))
        for id in sentinelIDs {
            #expect(try await storedCode(kit, handle, id: id) == "000")
        }
        for id in subjectIDs {
            let code = try await storedCode(kit, handle, id: id)
            #expect(code != "000")
            #expect(code != "362.4")
        }
    }
}
