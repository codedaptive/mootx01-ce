// UpgradeNoConcurrentWritersTests.swift
//
// Automated subset: custody under restart and upgrade.
//
//   (b) Simulated upgrade via GenerationStore: a generation bump under the old
//       lock prevents a stale caller from replaying its view, and a new holder
//       reading the bumped store correctly advances. No two concurrent writers
//       ever see the SAME generation — the old lock is invalidated before any
//       new writer proceeds.
//
// Tests use ProviderLock + GenerationStore directly for (b) because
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

// MARK: - (b) Simulated upgrade — no two concurrent writers

@Suite("CORE-09 (b): Simulated upgrade — GenerationStore prevents concurrent writers")
struct UpgradeNoConcurrentWritersTests {

    @Test("old provider's generation is invalidated before new writer proceeds")
    func oldGenerationInvalidatedBeforeNewWriter() throws {
        let scratch = ScratchDirectory()
        let lockFile = scratch.url.appendingPathComponent("provider.lock")
        let genFile = scratch.url.appendingPathComponent("generations.v1")

        // Provider1 holds the lock and records a generation bump (simulating
        // an activation).
        let handle1 = try ProviderLock.acquire(at: lockFile, context: .proof)
        let store = GenerationStore(fileURL: genFile)
        let gen1 = try store.initialize(lockProof: handle1.proof)
        // Bump provider generation to simulate provider1 being live.
        let gen1Active = try store.advance(
            to: gen1.bumpedProvider(), expecting: gen1, lockProof: handle1.proof
        )
        // provider generation is now 2.

        // Provider1 releases its lock (upgrade: old version exits).
        handle1.release()
        #expect(handle1.isReleased)

        // Provider2 (new version) acquires the lock.
        let handle2 = try ProviderLock.acquire(at: lockFile, context: .proof)
        defer { handle2.release() }

        // Provider2 reads the current durable state.
        let current = try #require(try store.load())
        #expect(current == gen1Active,
                "provider2 must see the generation provider1 wrote, not a reset")

        // Provider2 bumps its own provider generation.
        let gen2 = try store.advance(
            to: current.bumpedProvider(), expecting: current, lockProof: handle2.proof
        )
        #expect(gen2.provider == 3, "provider2's activation produces generation 3")

        // A stale caller using provider1's old view cannot overwrite provider2's
        // committed generation — mismatch is detected BEFORE any write.
        #expect(throws: DaemonProviderError.generationFault(.mismatch)) {
            // Caller expects gen1 (before provider1's bump), but current is gen1Active.
            _ = try store.advance(
                to: gen1.bumpedProvider(),
                expecting: gen1,          // stale expectation
                lockProof: handle2.proof
            )
        }
    }

    @Test("rollback of a generation is refused: old writer cannot replay its committed value")
    func rollbackRefused() throws {
        let scratch = ScratchDirectory()
        let lockFile = scratch.url.appendingPathComponent("provider.lock")
        let genFile = scratch.url.appendingPathComponent("generations.v1")

        let handle = try ProviderLock.acquire(at: lockFile, context: .proof)
        defer { handle.release() }
        let store = GenerationStore(fileURL: genFile)
        let gen = try store.initialize(lockProof: handle.proof)
        let advanced = try store.advance(
            to: gen.bumpedProvider(), expecting: gen, lockProof: handle.proof
        )
        // Writing the PRIOR (lower) value is a rollback: refused immediately.
        #expect(throws: DaemonProviderError.generationFault(.rollback)) {
            _ = try store.advance(
                to: gen,             // lower than `advanced`
                expecting: advanced,
                lockProof: handle.proof
            )
        }
    }

    @Test("proof proof is invalidated when lock is released: no stale writer can commit")
    func staleProofRefused() throws {
        let scratch = ScratchDirectory()
        let lockFile = scratch.url.appendingPathComponent("provider.lock")
        let genFile = scratch.url.appendingPathComponent("generations.v1")

        let handle = try ProviderLock.acquire(at: lockFile, context: .proof)
        let store = GenerationStore(fileURL: genFile)
        _ = try store.initialize(lockProof: handle.proof)
        let proof = handle.proof

        // Release the lock — proof is now stale.
        handle.release()
        #expect(proof.isLive == false, "proof must report stale after lock release")

        // Any attempt to write under a stale proof is refused before I/O.
        #expect(throws: DaemonProviderError.lockUnavailable) {
            _ = try store.advance(
                to: ProviderGenerations(credential: 1, provider: 2, descriptor: 0),
                expecting: ProviderGenerations(credential: 1, provider: 1, descriptor: 0),
                lockProof: proof
            )
        }
    }
}
