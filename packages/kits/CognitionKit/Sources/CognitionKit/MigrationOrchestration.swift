// MigrationOrchestration.swift
//
// The portable orchestration of MigrationBenchmark: the call sequence
// (derive → capture-each → benchmark, per plan) and the report assembly,
// expressed over a `RecipeSubstrate` seam (RecipeSubstrate.swift). This file
// holds the value types; `run` is in MigrationOrchestration+Run.swift. It has
// no dependency on the GeniusLocusKit estate, no actor, no UUID minting, and
// no clock.
//
// Why a seam: the sequencing logic (what is called, in what order, and how
// minted ids and benchmark results feed the ranked report) does not depend on
// any one substrate or async runtime. Abstracting the three substrate
// operations behind `RecipeSubstrate` lets that logic run against a
// deterministic in-memory fake in tests.
//
// Relationship to the production `MigrationBenchmark.run`:
//   - `run` is the live, async, GLK-backed, parallel-per-plan path.
//   - `MigrationOrchestration.run` is the synchronous, single-threaded,
//     substrate-agnostic REFERENCE for the same sequence.
//   - Both delegate every DECISION (C-13 gate, combined score, ranking,
//     tie-break, duplicate-plan guard, lost-concept union) to
//     `MigrationRanking`. The two cannot disagree on outcomes; the seam
//     adds only the portable call sequence, which ends with one
//     `disqualifyBranch` call per disqualified plan.
//
// Determinism: the result depends only on the substrate's answers, the
// plans, and the origin. A substrate that mints deterministic ids makes the
// assembled report and the recorded call sequence reproducible.

import Foundation

/// Portable migration-benchmark orchestration over the `RecipeSubstrate`
/// seam. All types here are identity-free value types.
public enum MigrationOrchestration {

    /// One origin reference entry — `(id, content)`, estate-free.
    public struct OriginEntry: Sendable, Equatable {
        public let id: String
        public let content: String
        public init(id: String, content: String) {
            self.id = id
            self.content = content
        }
    }

    /// One candidate plan's parameters, estate-free. These are the fields the
    /// capture path honours.
    public struct PlanInput: Sendable, Equatable {
        public let name: String
        public let room: String
        public let latticeCode: String
        public let embeddingModelID: String
        public let sensitivity: Int
        public init(
            name: String, room: String, latticeCode: String,
            embeddingModelID: String, sensitivity: Int
        ) {
            self.name = name
            self.room = room
            self.latticeCode = latticeCode
            self.embeddingModelID = embeddingModelID
            self.sensitivity = sensitivity
        }
    }

    /// A captured entry keyed by its minted drawer id — what `benchmark`
    /// scores against.
    public struct CorpusEntry: Sendable, Equatable {
        public let id: String
        public let content: String
        public init(id: String, content: String) {
            self.id = id
            self.content = content
        }
    }

    /// The recall-fidelity outcome a substrate returns for one branch.
    /// `notFound` is keyed by minted id (corpus id) — the benchmark's
    /// not-recalled signal.
    public struct BenchmarkOutcome: Sendable, Equatable {
        public let recallOverlap: Float
        public let meanReciprocalRank: Float
        public let notFound: [String]
        public init(
            recallOverlap: Float, meanReciprocalRank: Float, notFound: [String]
        ) {
            self.recallOverlap = recallOverlap
            self.meanReciprocalRank = meanReciprocalRank
            self.notFound = notFound
        }
    }

    /// One plan's full per-plan result, in input order — the branch id the
    /// substrate minted, its benchmark numbers, and its lost-concept set.
    public struct PlanResultCore: Sendable, Equatable {
        public let name: String
        public let branchID: String
        public let recallOverlap: Float
        public let meanReciprocalRank: Float
        public let lost: [String]
    }

    /// The assembled orchestration report: per-plan results (input order),
    /// the ranked survivors, the disqualified plans, and the advisory
    /// winner. The ranking fields come straight from `MigrationRanking`.
    public struct CoreReport: Sendable, Equatable {
        public let planResults: [PlanResultCore]
        public let rankings: [MigrationRanking.RankedPlan]
        public let disqualified: [MigrationRanking.DisqualifiedCore]
        public let winner: String?
    }
}
