// AdaptivePollScheduler harness integration: B's scheduler pulls A's pushed write through TwoEstateFixture.

import Testing
import Foundation
import ConvergenceKit
import PersistenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

// MARK: - Harness integration test

/// Integration test: write on A → push from A → B's AdaptivePollScheduler
/// pulls → B converges to A's state WITHOUT a manual `engineB.pull()` call.
///
/// This test proves the scheduler wiring end-to-end: the scheduler's pull
/// closure drives real convergence when backed by TwoEstateFixture's engines.
///
/// The scheduler sleeps 5 ms between pulls instead of its tier interval, so it
/// polls B continuously without monopolising the async runtime. The test waits
/// for B to pull A's write by checking every few milliseconds (`waitUntil`).
// .serialized: each test here runs a live poll loop against a fixture's engines;
// serializing keeps any two of them from competing.
@Suite("AdaptivePollScheduler — harness integration (CVK-ICLOUD P3-M2)", .serialized)
struct AdaptivePollSchedulerIntegrationTests {

    @Test("write on A → push A → B scheduler pulls → B converges without manual pull()")
    func schedulerDrivenConvergence() async throws {
        let fixture = try await TwoEstateFixture.make()

        // Create a scheduler for estate B whose sleep is 5 ms, not its tier interval.
        // The pull closure calls engineB.pull() directly — no manual pull() in the test.
        let scheduler = AdaptivePollScheduler(
            pull: { [fixture] in
                try await fixture.engineB.pull()
            },
            sleep: { _ in try await Task.sleep(for: .milliseconds(5)) }
        )
        await scheduler.start()

        // Write a row to estate A (this queues it in A's outbox via observer).
        let id = UUID()
        try await fixture.writeA(row: [
            "id":    .uuid(id),
            "title": .text("scheduler-driven"),
            "value": .int(42)
        ])

        // Push from A so the write is available in the shared CloudZoneFake.
        _ = try await fixture.engineA.push()

        // Wait for B's scheduler to pull A's write. The 30 s deadline only bounds a failure.
        _ = try await waitUntil { try await fixture.queryB(id: id) != nil }
        let row = try await fixture.queryB(id: id)

        // Explicit cleanup — cannot defer because stop() is actor-isolated async.
        await scheduler.stop()

        #expect(row != nil,
                "B should have A's write after scheduler polls (no manual pull() called)")
        if let r = row {
            // Verify the correct value arrived (not just a ghost row).
            let title = r["title"]
            #expect(title == .text("scheduler-driven"),
                    "B's pulled row should carry A's written value")
        }
    }

    // Tier reaching fast on a non-empty pull is covered by
    // AdaptivePollSchedulerUnitTests.nonEmptyPullResetsToFast. That test controls the
    // pull result, so the tier capture cannot race the scheduler loop.
    // PollTierPolicyTests covers the transition table. A harness-backed tier check
    // would need the harness loop to control the pull result.
}
