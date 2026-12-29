// RecallFrameGatedScoringTests+Exclusion.swift
// RecallFrameGatedScoringTests: tests A and B, restricted drawers never surface and the withheld count (suite declared in RecallFrameGatedScoringTests.swift).

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitTestSupport
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory

extension RecallFrameGatedScoringTests {
    // MARK: - A. Restricted drawer is never surfaced in recall results

    @Test func restrictedDrawerAbsentFromDefaultRecall() async throws {
        let (kit, handle) = try await provision(ownerSuffix: "drop-a")
        defer { Task { try? await kit.close(handle) } }

        // Admissible drawer: matches the query.
        let admissible = try await kit.capture(
            handle, admissibleFrame(content: "oracle probe canary admissible content"),
            mode: .impatient, now: Self.writeInstant)

        // Restricted drawer: matches the SAME query — the corpus index contains it.
        let restricted = try await kit.capture(
            handle, restrictedFrame(content: "oracle probe canary restricted content"),
            mode: .impatient, now: Self.writeInstant)

        let result = try await kit.recall(handle, recallRequest(query: "oracle probe canary"), now: Self.writeInstant)

        // The restricted drawer must be absent from all hit ids.
        #expect(!result.hits.contains { $0.id == restricted.id },
            "restricted drawer MUST be absent from default-frame recall results; hits: \(result.hits.map(\.id))")

        // The admissible drawer must still surface.
        #expect(result.hits.contains { $0.id == admissible.id },
            "admissible drawer MUST surface in recall; hits: \(result.hits.map(\.id))")
        #expect(result.withheldBySensitivity == 1,
            "the GLK result must carry the one default-ceiling exclusion")
    }

    @Test func withheldCountUsesQueriedCandidatesInsteadOfStoragePrefix() async throws {
        let (kit, handle) = try await provision(ownerSuffix: "withheld-query")
        defer { Task { try? await kit.close(handle) } }

        for index in 0..<65 {
            _ = try await kit.capture(
                handle,
                admissibleFrame(content: "unrelated storage prefix \(index)"),
                mode: .impatient, now: Self.writeInstant)
        }
        _ = try await kit.capture(
            handle,
            restrictedFrame(content: "unique queried restricted needle"),
            mode: .impatient, now: Self.writeInstant)

        let result = try await kit.recall(
            handle, recallRequest(query: "unique queried restricted needle", limit: 1), now: Self.writeInstant)

        #expect(result.withheldBySensitivity == 1,
            "withheld counting must evaluate the query candidate, not an arbitrary storage prefix")
    }

    // MARK: - B. Multiple restricted drawers — none surfaces, count is exact

    @Test func multipleRestrictedDrawersNeverSurface() async throws {
        let (kit, handle) = try await provision(ownerSuffix: "drop-b")
        defer { Task { try? await kit.close(handle) } }

        let contents = ["oracle probe canary alpha", "oracle probe canary beta",
                        "oracle probe canary gamma"]
        var admissibleIDs: Set<String> = []
        for c in contents {
            let d = try await kit.capture(handle, admissibleFrame(content: c), mode: .impatient, now: Self.writeInstant)
            admissibleIDs.insert(d.id)
        }

        var restrictedIDs: Set<String> = []
        for c in ["oracle probe canary rho", "oracle probe canary sigma",
                  "oracle probe canary tau"] {
            let d = try await kit.capture(handle, restrictedFrame(content: c), mode: .impatient, now: Self.writeInstant)
            restrictedIDs.insert(d.id)
        }

        let result = try await kit.recall(handle, recallRequest(query: "oracle probe canary"), now: Self.writeInstant)

        // No restricted hit must appear.
        let restrictedHits = result.hits.filter { restrictedIDs.contains($0.id) }
        #expect(restrictedHits.isEmpty,
            "no restricted drawer must appear in recall results; leaked ids: \(restrictedHits.map(\.id))")

        // All admissible drawers must be present.
        for id in admissibleIDs {
            #expect(result.hits.contains { $0.id == id },
                "admissible drawer \(id) must surface in recall")
        }
    }
}
