// CensusOneWriterTests.swift
//
// Automated subset: custody under restart and upgrade.
//
//   (c) Census after each transition: exactly one lock holder at every
//       transition boundary. Proven via EWOULDBLOCK: a third flock attempt
//       fails while the new holder holds, confirming no orphaned lock.
//
// Tests use ProviderLock + GenerationStore directly for (c) because
// the lock handle is encapsulated inside DaemonProvider's actor state.
// ActivationRaceTests.swift's concurrentRace checks the actor-level
// winner rule: exactly one activate() succeeds when both race the same root.
//
// Every clock is deterministic. No real Keychain, no real estate, no launchd.
// Filesystem work is in per-test 0o700 scratch directories.

import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - (c) Census: exactly one authoritative writer after each transition

@Suite("CORE-09 (c): Census — exactly one authoritative writer per transition")
struct CensusOneWriterTests {

    @Test("after SIGKILL simulation, exactly one holder: new provider (no orphaned lock)")
    func exactlyOneHolderAfterSigkill() throws {
        let scratch = ScratchDirectory()
        let lockFile = scratch.url.appendingPathComponent("provider.lock")

        // Provider1 acquires.
        let handle1 = try ProviderLock.acquire(at: lockFile, context: .proof)
        // SIGKILL: fd closed, flock released.
        handle1.release()

        // Provider2 acquires (immediate — no orphaned lock from provider1).
        let handle2 = try ProviderLock.acquire(at: lockFile, context: .proof)
        defer { handle2.release() }

        // Census: a third flock attempt fails — exactly ONE holder (provider2).
        // If provider1's lock were still held, this would give a different error.
        // The EWOULDBLOCK we get is EXCLUSIVELY from provider2's live flock.
        #expect(throws: DaemonProviderError.lockUnavailable) {
            _ = try ProviderLock.acquire(at: lockFile, context: .proof)
        }
    }

    @Test("after two transitions, generation counter reflects exactly two restarts (monotonic)")
    func generationReflectsTransitions() throws {
        let scratch = ScratchDirectory()
        let lockFile = scratch.url.appendingPathComponent("provider.lock")
        let genFile = scratch.url.appendingPathComponent("generations.v1")

        // Activation 1 (first run, initializes).
        let h1 = try ProviderLock.acquire(at: lockFile, context: .proof)
        let store = GenerationStore(fileURL: genFile)
        let gen1 = try store.initialize(lockProof: h1.proof)
        #expect(gen1.provider == 1, "initial provider generation is 1")
        h1.release()

        // Activation 2 (restart after SIGKILL).
        let h2 = try ProviderLock.acquire(at: lockFile, context: .proof)
        let gen2 = try store.advance(
            to: gen1.bumpedProvider(), expecting: gen1, lockProof: h2.proof
        )
        #expect(gen2.provider == 2)
        h2.release()

        // Activation 3 (second restart).
        let h3 = try ProviderLock.acquire(at: lockFile, context: .proof)
        defer { h3.release() }
        let gen3 = try store.advance(
            to: gen2.bumpedProvider(), expecting: gen2, lockProof: h3.proof
        )
        #expect(gen3.provider == 3,
                "after two restarts, provider counter must be 3 (monotonic, no gaps)")

        // Only one holder (h3) — census sees one authoritative writable estate.
        #expect(throws: DaemonProviderError.lockUnavailable) {
            _ = try ProviderLock.acquire(at: lockFile, context: .proof)
        }
    }

}
