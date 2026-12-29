// Over 150 lines: one suite's tests; the small-files rule starts a new test file past 300 lines.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

/// Fixed capture instant keeps fixture filing times deterministic.
private let estateDivergenceCaptureNow = Date(timeIntervalSince1970: 1_800_000_000)

private enum EstateDivergenceTestError: Error, Equatable {
    case sentinel
}

/// EstateDivergenceLens — federated-category lens (category 9,
/// SPEC § 4.2), the NON-private, same-device half: compare two estates'
/// room distributions by Jensen-Shannon / KL divergence (NeuronKit
/// `drift`) — low = organized alike, high = they diverge. The
/// coordinator holds both estates, so it's one recipe over two handles
/// reading BOTH estates' distributions directly (the privacy-preserving
/// federation half is MindOverlapLens). Read-only. Swift peer of
/// try_run_estate_divergence.
@Suite("EstateDivergenceTests")
struct EstateDivergenceTests {

    private var unconfirmed: LocusKit.RecallFrame {
        LocusKit.RecallFrame(filterChain: [.unconfirmed])
    }

    // CK-ED-1: two estates filed into disjoint rooms diverge sharply;
    // the lens computes one mind against another.
    @Test("disjoint minds diverge")
    func disjointMindsDiverge() async throws {
        let a = makeTestHandle()
        let b = makeTestHandle(estateUUID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2)))
        let rowsA = (0..<3).map { _ in makeTestDrawer(parentNodeId: "a-philosophy", filedAt: estateDivergenceCaptureNow) }
        let rowsB = (0..<3).map { _ in makeTestDrawer(parentNodeId: "b-cooking", filedAt: estateDivergenceCaptureNow) }
        let fake = RecipeEstateReadsFake(recallFrame: { handle, _ in
            handle == a ? rowsA : (handle == b ? rowsB : [])
        })
        await fake.scriptResolveNodeNames { handle, ids in
            if handle == a && ids == ["a-philosophy"] { return ["a-philosophy": (wing: "Agentic Memory", room: "philosophy")] }
            if handle == b && ids == ["b-cooking"] { return ["b-cooking": (wing: "Agentic Memory", room: "cooking")] }
            return [:]
        }

        let out = try await EstateDivergenceLens.run(
            reads: fake, handleA: a, handleB: b, frame: unconfirmed, now: estateDivergenceCaptureNow)
        #expect((await fake.calls).filter { $0.hasPrefix("recall(frame)") && $0.hasSuffix(" now: 1800000000.0") }.count == 2,
                "every recall runs at the caller's instant")

        #expect(out.aCount == 3)
        #expect(out.bCount == 3)
        #expect(out.divergence.jensenShannon > 0.5, "disjoint minds diverge")
    }

    // CK-ED-2: two estates organized the same way converge (near-zero
    // divergence).
    @Test("aligned minds converge")
    func alignedMindsConverge() async throws {
        let a = makeTestHandle()
        let b = makeTestHandle(estateUUID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2)))
        let rowsA = [makeTestDrawer(parentNodeId: "a-philosophy", filedAt: estateDivergenceCaptureNow)]
        let rowsB = [makeTestDrawer(parentNodeId: "b-philosophy", filedAt: estateDivergenceCaptureNow)]
        let fake = RecipeEstateReadsFake(recallFrame: { handle, _ in
            handle == a ? rowsA : (handle == b ? rowsB : [])
        })
        await fake.scriptResolveNodeNames { handle, ids in
            if handle == a && ids == ["a-philosophy"] { return ["a-philosophy": (wing: "Agentic Memory", room: "philosophy")] }
            if handle == b && ids == ["b-philosophy"] { return ["b-philosophy": (wing: "Agentic Memory", room: "philosophy")] }
            return [:]
        }

        let out = try await EstateDivergenceLens.run(
            reads: fake, handleA: a, handleB: b, frame: unconfirmed, now: estateDivergenceCaptureNow)

        #expect(abs(out.divergence.jensenShannon) < 1e-5, "aligned minds converge")
    }

    // CK-ED-3: either estate empty ⇒ zero divergence, in both argument
    // orders, with no room name read. Rust twin empty_estate_is_guarded.
    @Test("an empty estate is guarded to zero divergence")
    func emptyEstateIsGuarded() async throws {
        let a = makeTestHandle()
        let b = makeTestHandle(estateUUID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2)))
        let rowsA = [makeTestDrawer(parentNodeId: "a-philosophy", filedAt: estateDivergenceCaptureNow)]
        let fake = RecipeEstateReadsFake(recallFrame: { handle, _ in handle == a ? rowsA : [] })
        await fake.scriptResolveNodeNames { _, _ in [:] }

        let out = try await EstateDivergenceLens.run(
            reads: fake, handleA: a, handleB: b, frame: unconfirmed, now: estateDivergenceCaptureNow)
        #expect(!(await fake.calls).contains { $0.hasPrefix("resolveNodeNames") })
        #expect(out.aCount == 1)
        #expect(out.bCount == 0)
        #expect(out.divergence.jensenShannon == 0)
        #expect(out.divergence.klDivergence == 0)

        let reversed = try await EstateDivergenceLens.run(
            reads: fake, handleA: b, handleB: a, frame: unconfirmed, now: estateDivergenceCaptureNow)
        #expect(!(await fake.calls).contains { $0.hasPrefix("resolveNodeNames") })
        #expect(reversed.aCount == 0)
        #expect(reversed.bCount == 1)
        #expect(reversed.divergence.jensenShannon == 0)
        #expect(reversed.divergence.klDivergence == 0)
    }

    // CK-ED-4: shared unresolved parents key alike, distinct ones differ; Rust twin unresolved_node_falls_back_to_parent_id.
    @Test("unresolved nodes use their parent IDs")
    func unresolvedNodeFallsBackToParentId() async throws {
        let a = makeTestHandle()
        let b = makeTestHandle(estateUUID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2)))
        let rowsA = ["x", "y"].map { makeTestDrawer(parentNodeId: $0, filedAt: estateDivergenceCaptureNow) }
        let rowsB = ["x", "x"].map { makeTestDrawer(parentNodeId: $0, filedAt: estateDivergenceCaptureNow) }
        let fake = RecipeEstateReadsFake(recallFrame: { handle, _ in handle == a ? rowsA : rowsB })
        await fake.scriptResolveNodeNames { _, _ in [:] }

        let out = try await EstateDivergenceLens.run(
            reads: fake, handleA: a, handleB: b, frame: unconfirmed, now: estateDivergenceCaptureNow)
        #expect(out.divergence.jensenShannon > 0.1)
        #expect(out.aCount == 2)
        #expect(out.bCount == 2)

        let sharedRowsA = ["x", "x"].map { makeTestDrawer(parentNodeId: $0, filedAt: estateDivergenceCaptureNow) }
        let sharedRowsB = ["x", "x"].map { makeTestDrawer(parentNodeId: $0, filedAt: estateDivergenceCaptureNow) }
        let sharedFake = RecipeEstateReadsFake(recallFrame: { handle, _ in handle == a ? sharedRowsA : sharedRowsB })
        await sharedFake.scriptResolveNodeNames { _, _ in [:] }

        let shared = try await EstateDivergenceLens.run(
            reads: sharedFake, handleA: a, handleB: b, frame: unconfirmed, now: estateDivergenceCaptureNow)
        #expect(abs(shared.divergence.jensenShannon) < 1e-5)
        #expect(shared.aCount == 2)
        #expect(shared.bCount == 2)
    }

    // CK-ED-5: Rust twin resolver_error_propagates.
    @Test("resolver errors propagate")
    func resolverErrorPropagates() async throws {
        let a = makeTestHandle()
        let b = makeTestHandle(estateUUID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2)))
        let rows = [makeTestDrawer(parentNodeId: "x", filedAt: estateDivergenceCaptureNow)]
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in rows })
        await fake.scriptResolveNodeNames { handle, _ in
            if handle == a { return ["x": (wing: "wing", room: "room")] }
            throw EstateDivergenceTestError.sentinel
        }

        await #expect(throws: EstateDivergenceTestError.sentinel) {
            try await EstateDivergenceLens.run(reads: fake, handleA: a, handleB: b, frame: unconfirmed, now: estateDivergenceCaptureNow)
        }
    }

    // CK-ED-6: Rust twin estate_divergence_surfaces_recall_failure.
    @Test("recall failures propagate before name resolution")
    func estateDivergenceSurfacesRecallFailure() async throws {
        let a = makeTestHandle()
        let b = makeTestHandle(estateUUID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2)))
        let rows = [makeTestDrawer(parentNodeId: "x", filedAt: estateDivergenceCaptureNow)]
        let fake = RecipeEstateReadsFake(recallFrame: { handle, _ in
            if handle == a { return rows }
            throw EstateDivergenceTestError.sentinel
        })

        await #expect(throws: EstateDivergenceTestError.sentinel) {
            try await EstateDivergenceLens.run(reads: fake, handleA: a, handleB: b, frame: unconfirmed, now: estateDivergenceCaptureNow)
        }
        #expect(!(await fake.calls).contains { $0.hasPrefix("resolveNodeNames") })
    }
}
