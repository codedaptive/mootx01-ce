#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// SharedContentMigrationTests: the circuit breaker parks after three identical failures, resets on
// an explicit clear, and auto-clears a park from an earlier build.

extension SharedContentMigrationTests {
    // MARK: - Circuit-breaker

    /// An orphan chunk causes `canonicalValidated` to fail with
    /// `orphanedLegacySources` on every call (the state is never advanced
    /// because the error fires BEFORE `record.state = .canonicalValidated` is
    /// saved). After `sharedContentCircuitBreakerThreshold` (= 3) identical
    /// failures the circuit breaker parks the migration, and the 4th call
    /// returns `migrationParked` instead of repeating the same work.
    @Test func circuitBreakerParksAfterThreeIdenticalFailures() async throws {
        let (kit, handle, _, _, url) = try await makeLegacyEstate(
            drawerContents: ["cb-park fixture"], includeOrphanChunk: true)
        defer { try? FileManager.default.removeItem(at: url) }

        // Calls 1–2: each must fail with orphanedLegacySources; not yet parked.
        for i in 0..<2 {
            await #expect(
                throws: SharedContentMigrationError.self,
                "call \(i + 1) must fail with orphanedLegacySources"
            ) {
                try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
            }
            let isParked = await kit.sharedContentMigrationIsParked(handle: handle)
            #expect(!isParked, "not yet parked after only \(i + 1) failure(s)")
        }

        // Call 3: threshold reached — circuit breaker parks after this failure.
        await #expect(throws: SharedContentMigrationError.self) {
            try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        }
        #expect(
            await kit.sharedContentMigrationIsParked(handle: handle),
            "migration must be parked after 3 identical failures"
        )

        // Call 4: the park guard fires immediately, returning migrationParked.
        do {
            _ = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
            Issue.record("expected migrationParked on the 4th call but no error was thrown")
        } catch SharedContentMigrationError.migrationParked {
            // Expected: the parked guard returned before running any state-machine
            // step, so moot-mgr can detect this case and idle the respawn loop.
        } catch {
            Issue.record("expected migrationParked on 4th call, got \(error)")
        }
    }

    /// After an explicit `clearParkedSharedContentMigration`, the circuit-breaker
    /// failure count resets. A single subsequent failure does NOT re-park —
    /// only another CIRCUIT_BREAKER_THRESHOLD identical failures would.
    @Test func circuitBreakerExplicitClearResetsFailureCount() async throws {
        let (kit, handle, _, _, url) = try await makeLegacyEstate(
            drawerContents: ["cb-clear fixture"], includeOrphanChunk: true)
        defer { try? FileManager.default.removeItem(at: url) }

        // Drive to a parked state (3 identical failures).
        for _ in 0..<3 {
            _ = try? await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        }
        #expect(await kit.sharedContentMigrationIsParked(handle: handle))

        // Explicit clear resets the circuit breaker.
        try await kit.clearParkedSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(
            !(await kit.sharedContentMigrationIsParked(handle: handle)),
            "migration must not be parked after explicit clear"
        )

        // One failure after clear: failure count = 1, below the threshold.
        _ = try? await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(
            !(await kit.sharedContentMigrationIsParked(handle: handle)),
            "single failure after clear must not re-park (threshold is 3)"
        )
    }

    /// A park recorded by an EARLIER build auto-clears on the next run, so a
    /// binary carrying the fix gets a fresh attempt with no operator action.
    ///
    /// This is the guarantee `sharedContentMigrationVersion` exists to provide,
    /// and it had no test. beta-08 shipped the ee#49 repair without bumping the
    /// token, so every estate parked by the beta-07 failure stayed parked on the
    /// fixed binary and had to be unparked by hand with SQL — the fix was
    /// withheld from exactly the estates it was written for. This test fails if
    /// the auto-clear comparison is removed or inverted; it does NOT (and
    /// cannot) verify that a future author remembers to bump the constant, so
    /// the file-level doc comment on `sharedContentMigrationVersion` carries
    /// that instruction.
    @Test func circuitBreakerParkFromAnEarlierBuildAutoClears() async throws {
        let (kit, handle, _, _, url) = try await makeLegacyEstate(
            drawerContents: ["cb-version fixture"], includeOrphanChunk: true)
        defer { try? FileManager.default.removeItem(at: url) }

        // Drive to a parked state under the CURRENT token.
        for _ in 0..<3 {
            _ = try? await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        }
        #expect(await kit.sharedContentMigrationIsParked(handle: handle))

        // Rewrite the stored token to simulate a park left behind by an older
        // build — exactly the on-disk state of a beta-07-parked estate opened
        // by a later binary.
        let storage = try await kit.migrationStorage(for: handle)
        let store = SharedContentMigrationStore(storage: storage)
        var record = try #require(await store.load())
        record.circuitBreaker?.parkedUnderMigrationVersion = "some-earlier-build"
        try await store.save(record, now: now)

        // The park no longer applies: the new build owns a fresh attempt.
        #expect(
            !(await kit.sharedContentMigrationIsParked(handle: handle)),
            "a park recorded under an earlier token must not gate the current build"
        )

        // And the next run must actually ATTEMPT the migration rather than
        // short-circuiting on the parked guard. This fixture still fails (the
        // orphan chunk is unresolved), which is the proof it ran: a parked
        // guard returns .migrationParked without touching the state machine.
        do {
            _ = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
            Issue.record("fixture is expected to fail on orphanedLegacySources")
        } catch SharedContentMigrationError.migrationParked {
            Issue.record("auto-clear failed: the parked guard fired under a stale token")
        } catch {
            // Expected: a real migration attempt that failed on its own merits.
        }
    }
}

#endif
