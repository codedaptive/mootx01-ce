// DeclaredStateSweepReceiverSnapshotTests.swift
//
// G8 receiver snapshot eligibility sweeps for the fact and lattice tasks. The fixtures
// and the G7/G8 contract notes are in DeclaredStateLivenessReceiverTests.swift.

import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

@_spi(Testing) @testable import GeniusLocusKit
@testable import LocusKit

// MARK: - G8: receiver snapshot eligibility

@Suite("G8 receiver snapshot eligibility state liveness", .serialized)
struct DeclaredStateSweepReceiverSnapshotTests {
    /// The receiver policy that admits the fixture's result under its own task, as the
    /// P14 sync fixtures build it.
    private static func policies(_ result: DerivationResult) -> DerivationReceiverPolicies {
        DerivationReceiverPolicies(accepted: [DerivationAcceptancePolicy(taskID: result.workKey.taskID,
            semanticRecipeID: result.workKey.semanticRecipeID, catalogID: result.workKey.catalogID,
            targetPolicyRevision: result.workKey.targetPolicyRevision, qualityRanks: [result.qualityProfileID: 1])])
    }

    /// Sets the source drawer's state to `raw`, then runs acceptance for the fixture's result.
    private static func disposition(_ fixture: AcceptedFactFixture, raw: Int64) async throws -> DerivationDisposition {
        _ = try await fixture.storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .bitmap(raw)],
            where: .eq(Column(table: "drawers", name: "id"), .text(fixture.sourceID)))
        return try await fixture.kit.acceptTransferredDerivation(fixture.handle, resultID: fixture.accepted.resultID,
            policies: policies(fixture.accepted), now: AcceptedFactFixtureBuilder.now)
    }

    /// Precondition: a live source's accepted fact result is retained through acceptance.
    /// A failure here is a fixture problem, not a liveness result.
    @Test("G8 precondition: a live source's accepted fact result is retained")
    func liveSourceIsRetained() async throws {
        let fixture = try await AcceptedFactFixtureBuilder.make("g8-precondition")
        #expect(try await Self.disposition(fixture, raw: 0) == .retained,
                "raw 0 is a live fact source and its accepted result must be retained")
    }

    /// The fact task's snapshot is eligible for exactly A16 across 0..<64.
    @Test("G8: the receiver snapshot is eligible for exactly A16 across 0..<64")
    func receiverSnapshotAdmitsExactlyA16() async throws {
        let fixture = try await AcceptedFactFixtureBuilder.make("g8-sweep")
        var admitted = Set<Int>()
        var dispositions: [Int: DerivationDisposition] = [:]
        for raw in 0..<64 {
            let outcome = try await Self.disposition(fixture, raw: Int64(raw))
            dispositions[raw] = outcome
            if outcome == .retained { admitted.insert(raw) }
        }
        // Eligibility is decided before the revision and acceptance checks. Anything that
        // is not `.retained` and not `.refused` came from a later check, so it is named.
        let otherOutcomes = dispositions.filter { $0.value != .retained && $0.value != .refused }
            .sorted { $0.key < $1.key }.prefix(3).map { "raw \($0.key): \($0.value.rawValue)" }
        let expected = DeclaredStateSweepContract.factExtractionSource
        #expect(admitted == expected,
                "\(DeclaredStateSweepContract.diff(admitted, expected)); non-refused non-retained: \(otherOutcomes.joined(separator: " | "))")
    }

    /// Sets the lattice source drawer's state to `raw`, then runs acceptance for the lattice
    /// fixture's result. The lattice revision carries the adjective, so a raw other than the
    /// accepted one cannot return `.retained`.
    private static func latticeDisposition(_ fixture: AcceptedLatticeFixture, raw: Int64) async throws -> DerivationDisposition {
        _ = try await fixture.storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .bitmap(raw)],
            where: .eq(Column(table: "drawers", name: "id"), .text(fixture.sourceID)))
        return try await fixture.kit.acceptTransferredDerivation(fixture.handle, resultID: fixture.accepted.resultID,
            policies: .init(accepted: [fixture.acceptancePolicy], lattice: [fixture.receiverProfile]),
            now: AcceptedLatticeFixtureBuilder.now)
    }

    /// Precondition: a live source's scored lattice result is retained through acceptance.
    /// A failure here is a fixture problem, not a liveness result.
    @Test("G8 lattice precondition: a live source's accepted lattice result is retained")
    func latticeSourceIsRetained() async throws {
        let fixture = try await AcceptedLatticeFixtureBuilder.make("g8-lattice-precondition")
        #expect(try await Self.latticeDisposition(fixture, raw: 0) == .retained,
                "raw 0 is a live lattice source and its accepted result must be retained")
    }

    /// The lattice task's snapshot is eligible for exactly Cluster A across 0..<64. Its
    /// revision carries the adjective, so an eligible raw other than the accepted one returns
    /// `.stale` after eligibility passes. The admitted predicate is therefore "not refused":
    /// eligibility is decided before the revision check, so a refusal is the eligibility answer.
    @Test("G8 lattice: the receiver snapshot is eligible for exactly Cluster A across 0..<64")
    func latticeSnapshotAdmitsExactlyClusterA() async throws {
        let fixture = try await AcceptedLatticeFixtureBuilder.make("g8-lattice-sweep")
        var dispositions: [Int: DerivationDisposition] = [:]
        for raw in 0..<64 {
            dispositions[raw] = try await Self.latticeDisposition(fixture, raw: Int64(raw))
        }
        let admitted = Set(dispositions.filter { $0.value != .refused }.keys)
        let expected = DeclaredStateSweepContract.clusterA
        let disagreeing = admitted.symmetricDifference(expected).sorted().map { raw -> String in
            "raw \(raw): \(dispositions[raw].map { String(describing: $0) } ?? "none")"
        }
        #expect(admitted == expected,
                "\(DeclaredStateSweepContract.diff(admitted, expected)); outcomes of disagreeing raws: \(disagreeing.joined(separator: " | "))")
    }
}
