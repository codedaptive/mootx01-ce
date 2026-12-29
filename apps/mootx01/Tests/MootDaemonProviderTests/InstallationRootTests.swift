// One suite's tests (176 lines): the test rule keeps one suite under 300 lines in one file.
import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// MARK: - Lock ordering and race, K_install custody

@Suite("K_install custody (Perkins P5)")
struct InstallationRootTests {

    private func authority(
        _ keychain: CountingKeychain,
        random: SeededRandom = SeededRandom()
    ) throws -> InstallationRootAuthority {
        InstallationRootAuthority(
            keychain: keychain,
            eligibility: try makeEligibility(),
            randomBytes: random.closure
        )
    }

    @Test("an existing valid root is reused, never re-minted")
    func existingReused() throws {
        let recorder = CallRecorder()
        let keychain = CountingKeychain(recorder: recorder, scriptedReads: [.found([UInt8](repeating: 9, count: 32))])
        let lockScratch = ScratchDirectory()
        let handle = try ProviderLock.acquire(at: lockScratch.url.appendingPathComponent("l"))
        let root = try authority(keychain).ensureRoot(lockProof: handle.proof)
        #expect(root.provenance == .existing)
        #expect(root.bytes == [UInt8](repeating: 9, count: 32))
        #expect(recorder.count(prefix: "keychain.add") == 0)
        handle.release()
    }

    @Test("genuine absence plus eligibility plus lock licenses a 32-byte mint from injected randomness")
    func genuineAbsenceMints() throws {
        let recorder = CallRecorder()
        let keychain = CountingKeychain(recorder: recorder)
        let random = SeededRandom(seed: 41)
        let lockScratch = ScratchDirectory()
        let handle = try ProviderLock.acquire(at: lockScratch.url.appendingPathComponent("l"))
        let root = try authority(keychain, random: random).ensureRoot(lockProof: handle.proof)
        #expect(root.provenance == .minted)
        #expect(root.bytes.count == FirstPartyAuthProtocol.rootKeyByteCount)
        // Deterministic randomness: the minted bytes are the seeded pattern.
        #expect(root.bytes == [UInt8](repeating: 42, count: 32))
        #expect(keychain.stored == root.bytes)
        #expect(recorder.count(prefix: "keychain.add") == 1)
        handle.release()
    }

    @Test("the mint uses the exact MACD-2b service, account, and expanded group")
    func mintUsesContractConstants() throws {
        let recorder = CallRecorder()
        let keychain = CountingKeychain(recorder: recorder)
        let lockScratch = ScratchDirectory()
        let handle = try ProviderLock.acquire(at: lockScratch.url.appendingPathComponent("l"))
        _ = try authority(keychain).ensureRoot(lockProof: handle.proof)
        let adds = recorder.events.filter { $0.hasPrefix("keychain.add") }
        #expect(adds.count == 1)
        #expect(adds[0].contains("service=\(ServingProfile.mootx01.keychainService)"))
        #expect(adds[0].contains("account=\(ServingProfile.mootx01.keychainAccount)"))
        #expect(adds[0].contains("group=\(testTeam).\(ProviderEligibilityJudge.requiredKeychainGroupSuffix)"))
        handle.release()
    }

    @Test("errSecMissingEntitlement is fatal and never licenses a mint")
    func missingEntitlementFatal() throws {
        let recorder = CallRecorder()
        let keychain = CountingKeychain(recorder: recorder, scriptedReads: [.missingEntitlement])
        let lockScratch = ScratchDirectory()
        let handle = try ProviderLock.acquire(at: lockScratch.url.appendingPathComponent("l"))
        #expect(throws: DaemonProviderError.keychainFatal(.missingEntitlement)) {
            _ = try authority(keychain).ensureRoot(lockProof: handle.proof)
        }
        #expect(recorder.count(prefix: "keychain.add") == 0)
        handle.release()
    }

    @Test("a locked keychain is fatal, not absence")
    func interactionRequiredFatal() throws {
        let recorder = CallRecorder()
        let keychain = CountingKeychain(recorder: recorder, scriptedReads: [.interactionRequired])
        let lockScratch = ScratchDirectory()
        let handle = try ProviderLock.acquire(at: lockScratch.url.appendingPathComponent("l"))
        #expect(throws: DaemonProviderError.keychainFatal(.interactionRequired)) {
            _ = try authority(keychain).ensureRoot(lockProof: handle.proof)
        }
        #expect(recorder.count(prefix: "keychain.add") == 0)
        handle.release()
    }

    @Test("any other keychain error is fatal, not absence")
    func unavailableFatal() throws {
        let recorder = CallRecorder()
        let keychain = CountingKeychain(recorder: recorder, scriptedReads: [.unavailable])
        let lockScratch = ScratchDirectory()
        let handle = try ProviderLock.acquire(at: lockScratch.url.appendingPathComponent("l"))
        #expect(throws: DaemonProviderError.keychainFatal(.unavailable)) {
            _ = try authority(keychain).ensureRoot(lockProof: handle.proof)
        }
        #expect(recorder.count(prefix: "keychain.add") == 0)
        handle.release()
    }

    @Test("a wrong-length item is corruption, fatal, never re-minted")
    func wrongLengthCorrupt() throws {
        let recorder = CallRecorder()
        let keychain = CountingKeychain(recorder: recorder, scriptedReads: [.found([1, 2, 3])])
        let lockScratch = ScratchDirectory()
        let handle = try ProviderLock.acquire(at: lockScratch.url.appendingPathComponent("l"))
        #expect(throws: DaemonProviderError.keychainFatal(.corrupted)) {
            _ = try authority(keychain).ensureRoot(lockProof: handle.proof)
        }
        #expect(recorder.count(prefix: "keychain.add") == 0)
        handle.release()
    }

    @Test("a post-mint read-back disagreement is fatal")
    func disagreementFatal() throws {
        let recorder = CallRecorder()
        let keychain = CountingKeychain(recorder: recorder)
        keychain.corruptOnAdd = [UInt8](repeating: 0xEE, count: 32)
        let lockScratch = ScratchDirectory()
        let handle = try ProviderLock.acquire(at: lockScratch.url.appendingPathComponent("l"))
        #expect(throws: DaemonProviderError.keychainFatal(.disagreement)) {
            _ = try authority(keychain).ensureRoot(lockProof: handle.proof)
        }
        handle.release()
    }

    @Test("losing the add race to an identical item is benign; to a different item, fatal")
    func duplicateAdd() throws {
        // Identical: the duplicate re-read returns the same bytes the mint
        // attempted — treated as an existing root.
        let recorderSame = CallRecorder()
        let same = CountingKeychain(
            recorder: recorderSame,
            scriptedReads: [.notFound, .found([UInt8](repeating: 42, count: 32))],
            scriptedAdd: .duplicate
        )
        let lockScratch = ScratchDirectory()
        let handle = try ProviderLock.acquire(at: lockScratch.url.appendingPathComponent("l"))
        let root = try authority(same, random: SeededRandom(seed: 41)).ensureRoot(lockProof: handle.proof)
        #expect(root.provenance == .existing)
        #expect(root.bytes == [UInt8](repeating: 42, count: 32))

        // Different: disagreement.
        let recorderDiff = CallRecorder()
        let different = CountingKeychain(
            recorder: recorderDiff,
            scriptedReads: [.notFound, .found([UInt8](repeating: 0xAB, count: 32))],
            scriptedAdd: .duplicate
        )
        #expect(throws: DaemonProviderError.keychainFatal(.disagreement)) {
            _ = try authority(different, random: SeededRandom(seed: 41)).ensureRoot(lockProof: handle.proof)
        }
        handle.release()
    }

    @Test("readRoot reports genuine absence as nil and every fault as fatal")
    func readOnlyMatrix() throws {
        let notFound = CountingKeychain(recorder: CallRecorder(), scriptedReads: [.notFound])
        #expect(try authority(notFound).readRoot() == nil)

        let entitlement = CountingKeychain(recorder: CallRecorder(), scriptedReads: [.missingEntitlement])
        #expect(throws: DaemonProviderError.keychainFatal(.missingEntitlement)) {
            _ = try authority(entitlement).readRoot()
        }
        let malformed = CountingKeychain(recorder: CallRecorder(), scriptedReads: [.found([0])])
        #expect(throws: DaemonProviderError.keychainFatal(.corrupted)) {
            _ = try authority(malformed).readRoot()
        }
    }
}
