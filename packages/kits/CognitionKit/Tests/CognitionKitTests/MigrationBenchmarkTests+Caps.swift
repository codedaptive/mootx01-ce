// MigrationBenchmarkTests+Caps.swift
//
// Input guards that refuse a run before any branch is derived: the plan cap,
// the origin-entry cap and empty plans.

import Testing
import Foundation
import CorpusKit
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import Synchronization
@testable import CognitionKit

extension MigrationBenchmarkTests {

    @Test("over-cap plan count throws tooManyPlans before deriving")
    func overCapPlanCountThrows() async throws {
        let kit = GeniusLocusKit()
        let handle = makeTestHandle()
        let origin = ExternalCorpus(name: "src", entries: [
            ExternalEntry(id: "a", content: "anything", tags: []),
        ])
        let plans = (0...MigrationBenchmark.maxPlans).map {
            plan("plan-\($0)", room: "r\($0)", code: "000")
        }
        let input = MigrationBenchmark.Input(origin: origin, plans: plans, now: benchmarkNow)
        await #expect {
            _ = try await MigrationBenchmark().run(input: input, estate: handle, kit: kit)
        } throws: { error in
            guard case RecipeError.tooManyPlans = error else { return false }
            return true
        }
    }

    @Test("over-cap origin entries throws tooManyOriginEntries before deriving")
    func overCapOriginEntriesThrows() async throws {
        let kit = GeniusLocusKit()
        let handle = makeTestHandle()
        let entries = (0...MigrationBenchmark.maxOriginEntries).map {
            ExternalEntry(id: "e\($0)", content: "c\($0)", tags: [])
        }
        let origin = ExternalCorpus(name: "src", entries: entries)
        let input = MigrationBenchmark.Input(
            origin: origin, plans: [plan("only", room: "r1", code: "000")], now: benchmarkNow)
        await #expect {
            _ = try await MigrationBenchmark().run(input: input, estate: handle, kit: kit)
        } throws: { error in
            guard case RecipeError.tooManyOriginEntries = error else { return false }
            return true
        }
    }

    @Test("empty plans throws insufficientBranches")
    func emptyPlansThrowsInsufficientBranches() async throws {
        let kit = GeniusLocusKit()
        let handle = makeTestHandle()
        let origin = ExternalCorpus(name: "src", entries: [
            ExternalEntry(id: "a", content: "anything", tags: []),
        ])
        let input = MigrationBenchmark.Input(origin: origin, plans: [], now: benchmarkNow)

        await #expect(throws: RecipeError.insufficientBranches(minimum: 1, provided: 0)) {
            try await MigrationBenchmark().run(input: input, estate: handle, kit: kit)
        }
    }
}
