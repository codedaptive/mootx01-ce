// MigrationBenchmarkTests+PromotedRowStamps.swift
//
// A promoted row in the parent estate keeps the event time its branch row
// was captured with, not the later confirmation instant.

import Testing
import Foundation
import CorpusKit
import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

extension MigrationBenchmarkTests {

    /// Swift twin of Rust `migration_run_and_confirm_stamp_pinned_milliseconds`
    /// (AriaMcpKit, migration_dispatch_clock_tests.rs): run at P, confirm at P + 1000 ms.
    @Test("migration run and confirm keep the run instant as the promoted row's event time")
    func migrationRunAndConfirmStampPinnedMilliseconds() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (kit, handle) = try await makeEstate()
            let origin = ExternalCorpus(name: "src", entries: [
                ExternalEntry(id: "a", content: "migrated entry", tags: []),
            ])
            let input = MigrationBenchmark.Input(
                origin: origin, plans: [plan("flat", room: "r1", code: "000")], now: benchmarkNow)
            let recipe = MigrationBenchmark()
            let out = try await recipe.run(input: input, estate: handle, kit: kit)
            // `.full` hydration: rows are told apart by content, which `.structured` does not read.
            let frame = LocusKit.RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full)

            // Migrated entries take Input.now as their event time (SPEC § 4.1).
            let branch = try #require(out.branchesByPlan["flat"])
            let branchRow = try #require(try await branch.recall(frame, now: benchmarkNow).first { $0.content == "migrated entry" })
            #expect(branchRow.eventTime == benchmarkNow)

            // One second later, so an event time replaced by the confirm instant shows.
            try await recipe.confirmPromotion(
                winnerPlanName: "flat", output: out, estate: handle, kit: kit,
                now: benchmarkNow.addingTimeInterval(1))

            let promoted = try #require(try await kit.recall(handle, frame, now: benchmarkNow).first { $0.content == "migrated entry" })
            #expect(promoted.eventTime == benchmarkNow)
            // The Rust twin's filed-time half is not asserted: COGNITIONKIT_SPEC § 4.1 "The confirmation instant"
            // says promoted rows' stored filing time is not yet the caller's instant (NeuronKit clock limit, open downstream).
        }
    }
}
