import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Lock ordering and race, K_install custody

@Suite("Exclusive provider lock (Perkins P4)")
struct ProviderLockTests {

    @Test("the lock is exclusive: a second acquisition refuses")
    func exclusive() throws {
        let scratch = ScratchDirectory()
        let lockURL = scratch.url.appendingPathComponent("provider.lock")
        let held = try ProviderLock.acquire(at: lockURL)
        #expect(throws: DaemonProviderError.lockUnavailable) {
            _ = try ProviderLock.acquire(at: lockURL)
        }
        held.release()
    }

    @Test("release makes the lock acquirable again")
    func releaseReacquire() throws {
        let scratch = ScratchDirectory()
        let lockURL = scratch.url.appendingPathComponent("provider.lock")
        let first = try ProviderLock.acquire(at: lockURL)
        first.release()
        let second = try ProviderLock.acquire(at: lockURL)
        second.release()
    }

    @Test("a proof from a released handle is stale and refuses everywhere it is consumed")
    func staleProofRefused() throws {
        let scratch = ScratchDirectory()
        let handle = try ProviderLock.acquire(at: scratch.url.appendingPathComponent("provider.lock"))
        let proof = handle.proof
        #expect(proof.isLive)
        handle.release()
        #expect(!proof.isLive)

        // K_install mint refuses under a stale proof.
        let keychain = CountingKeychain(recorder: CallRecorder())
        let authority = InstallationRootAuthority(
            keychain: keychain, eligibility: try makeEligibility(),
            randomBytes: SeededRandom().closure
        )
        #expect(throws: DaemonProviderError.lockUnavailable) {
            _ = try authority.ensureRoot(lockProof: proof)
        }
        #expect(keychain.recorder.count(prefix: "keychain.add") == 0)

        // Generation writes refuse under a stale proof.
        let store = GenerationStore(fileURL: scratch.url.appendingPathComponent("generations.v1"))
        #expect(throws: DaemonProviderError.lockUnavailable) {
            _ = try store.initialize(lockProof: proof)
        }

        // A fresh handle over the same lock file vends live proofs again.
        let fresh = try ProviderLock.acquire(at: scratch.url.appendingPathComponent("provider.lock"))
        _ = try store.initialize(lockProof: fresh.proof)
        fresh.release()
    }

    @Test("a symlinked lock path is refused before flocking anything")
    func symlinkedLockRefused() throws {
        let scratch = ScratchDirectory()
        let real = scratch.url.appendingPathComponent("elsewhere")
        try Data().write(to: real)
        let lockURL = scratch.url.appendingPathComponent("provider.lock")
        try FileManager.default.createSymbolicLink(at: lockURL, withDestinationURL: real)
        #expect(throws: DaemonProviderError.hygieneViolation(.symlink)) {
            _ = try ProviderLock.acquire(at: lockURL)
        }
    }
}
