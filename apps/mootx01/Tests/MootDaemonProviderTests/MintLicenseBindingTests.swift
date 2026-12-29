// One suite's tests (159 lines): the test rule keeps one suite under 300 lines in one file.
import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// Estate convergence adversarial matrix: mint license bound to the production lock layout.
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.
// Shared fixtures: EstateConvergenceSupport.swift.

// MARK: - 1. Mint license binds to the production lock layout

private func fixedRandom(_ byte: UInt8) -> ProviderRandomness {
    { count in [UInt8](repeating: byte, count: count) }
}

/// A Keychain fake that CLAIMS the production marker: pairing it with a
/// non-production lock proof must refuse before any add is reachable.
private final class MarkedProductionKeychain: KeychainItemAuthority, ProductionCredentialAuthority, @unchecked Sendable {
    private let lock = NSLock()
    private(set) var copyCalls = 0
    private(set) var addCalls = 0
    func copyItem(service: String, account: String, accessGroup: String) -> KeychainReadResult {
        lock.lock(); defer { lock.unlock() }
        copyCalls += 1
        return .notFound
    }
    func addItem(service: String, account: String, accessGroup: String, data: [UInt8]) -> KeychainWriteStatus {
        lock.lock(); defer { lock.unlock() }
        addCalls += 1
        return .added
    }
}

/// An unmarked fake with the same behavior — the control arm.
private final class UnmarkedKeychain: KeychainItemAuthority, @unchecked Sendable {
    private let lock = NSLock()
    private(set) var stored: [UInt8]?
    func copyItem(service: String, account: String, accessGroup: String) -> KeychainReadResult {
        lock.lock(); defer { lock.unlock() }
        if let stored { return .found(stored) }
        return .notFound
    }
    func addItem(service: String, account: String, accessGroup: String, data: [UInt8]) -> KeychainWriteStatus {
        lock.lock(); defer { lock.unlock() }
        stored = data
        return .added
    }
}

private func judgedEligibility() throws -> ProviderEligibility {
    try ProviderEligibilityJudge.judge(SignedProcessIdentity(
        signingClass: .developerID,
        teamIdentifier: "TEAM123456",
        applicationGroups: [ProviderEligibilityJudge.requiredAppGroup],
        keychainAccessGroups: ["TEAM123456." + ProviderEligibilityJudge.requiredKeychainGroupSuffix],
        bundleIdentifier: "com.codedaptive.mootx01.test"
    ))
}

@Suite("P-c2-1 — mint license bound to production lock layout")
struct MintLicenseBindingTests {

    @Test("layout resolution stamps production vs proof context")
    func layoutContext() throws {
        struct FixedResolver: ProviderRootResolving {
            let base: URL
            func containerURL(forSecurityApplicationGroupIdentifier groupIdentifier: String) -> URL? { base }
        }
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let production = try ProviderRootLayout.resolve(
            resolver: FixedResolver(base: scratch.url), groupIdentifier: "g", proofContext: nil
        )
        #expect(production.context == .production)
        let proof = try ProviderRootLayout.resolve(
            resolver: FixedResolver(base: scratch.url), groupIdentifier: "g",
            proofContext: UUID().uuidString
        )
        #expect(proof.context == .proof)
    }

    @Test("a proof-layout lock proof refuses a production-marker mint before any add")
    func proofLayoutRefusesProductionMint() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let handle = try ProviderLock.acquire(
            at: scratch.url.appendingPathComponent("provider.lock"), context: .proof
        )
        defer { handle.release() }
        let keychain = MarkedProductionKeychain()
        let authority = InstallationRootAuthority(
            keychain: keychain, eligibility: try judgedEligibility(), randomBytes: fixedRandom(9)
        )
        #expect(throws: DaemonProviderError.keychainFatal(.proofContextRefused)) {
            _ = try authority.ensureRoot(lockProof: handle.proof)
        }
        // The refusal is BEFORE SecItemAdd is reachable — and before the read,
        // because a production credential must not even be probed under a
        // proof-layout lock.
        #expect(keychain.addCalls == 0)
    }

    @Test("the defaulted acquire context is fail-closed (counts as non-production)")
    func defaultedContextFailsClosed() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        // No context argument: the default context, treated as non-production.
        let handle = try ProviderLock.acquire(at: scratch.url.appendingPathComponent("provider.lock"))
        defer { handle.release() }
        let keychain = MarkedProductionKeychain()
        let authority = InstallationRootAuthority(
            keychain: keychain, eligibility: try judgedEligibility(), randomBytes: fixedRandom(9)
        )
        #expect(throws: DaemonProviderError.keychainFatal(.proofContextRefused)) {
            _ = try authority.ensureRoot(lockProof: handle.proof)
        }
        #expect(keychain.addCalls == 0)
    }

    @Test("a production-layout lock proof licenses the mint for a production-marker authority")
    func productionLayoutLicensesMint() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let handle = try ProviderLock.acquire(
            at: scratch.url.appendingPathComponent("provider.lock"), context: .production
        )
        defer { handle.release() }
        let keychain = MarkedProductionKeychain()
        let authority = InstallationRootAuthority(
            keychain: keychain, eligibility: try judgedEligibility(), randomBytes: fixedRandom(9)
        )
        // The marked fake reports notFound then added; readback compares.
        // Its copyItem always answers notFound, so the post-add readback
        // disagrees — which is FINE for this test's purpose: the add was
        // REACHED (license granted); the disagreement then refuses.
        #expect(throws: DaemonProviderError.keychainFatal(.disagreement)) {
            _ = try authority.ensureRoot(lockProof: handle.proof)
        }
        #expect(keychain.addCalls == 1)
    }

    @Test("an unmarked (test) authority mints under any layout, unchanged from c1")
    func unmarkedAuthorityUnchanged() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let handle = try ProviderLock.acquire(at: scratch.url.appendingPathComponent("provider.lock"))
        defer { handle.release() }
        let keychain = UnmarkedKeychain()
        let authority = InstallationRootAuthority(
            keychain: keychain, eligibility: try judgedEligibility(), randomBytes: fixedRandom(9)
        )
        let root = try authority.ensureRoot(lockProof: handle.proof)
        #expect(root.provenance == .minted)
    }
}
