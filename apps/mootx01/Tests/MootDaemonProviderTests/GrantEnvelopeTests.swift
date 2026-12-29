// One suite's tests (287 lines): the test rule keeps one suite under 300 lines in one file.
import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib
import SubstrateKernel

// Estate convergence adversarial matrix: grant envelope MAC / expiry / binding / replay /
// journal-first ordering / fail-closed journal.
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.
// Shared fixtures: EstateConvergenceSupport.swift.

// MARK: - 4. Grant envelope — MAC / expiry / binding / replay / journal-first

private let providerInstance = UUID(uuidString: "AAAAAAAA-0000-4000-8000-000000000001")!
private let otherInstance = UUID(uuidString: "AAAAAAAA-0000-4000-8000-000000000002")!

private func makeChallenge(now: UInt64 = 1_000) -> MigrationChallenge {
    MigrationChallenge(
        challengeIdentifier: UUID(uuidString: "CCCCCCCC-0000-4000-8000-000000000001")!,
        providerInstance: providerInstance,
        candidateClass: .sandboxedPro,
        nonce: [UInt8](repeating: 0x11, count: 32),
        issuedAt: now,
        expiresAt: now + MigrationChallenge.challengeLifetime,
        credentialGeneration: fixedGenerations.credential,
        providerGeneration: fixedGenerations.provider,
        descriptorGeneration: fixedGenerations.descriptor
    )
}

private func makeEnvelope(
    challenge: MigrationChallenge,
    bookmark: [UInt8] = [UInt8]("bookmark-bytes".utf8),
    instance: UUID = providerInstance,
    candidateClass: EstateCandidateClass = .sandboxedPro,
    credential: UInt64 = fixedGenerations.credential,
    issuedAt: UInt64 = 1_010,
    expiresAt: UInt64 = 1_010 + MigrationGrantEnvelope.grantLifetime
) -> MigrationGrantEnvelope {
    MigrationGrantEnvelope(
        grantIdentifier: UUID(uuidString: "DDDDDDDD-0000-4000-8000-000000000001")!,
        providerInstance: instance,
        candidateClass: candidateClass,
        challengeIdentifier: challenge.challengeIdentifier,
        credentialGeneration: credential,
        providerGeneration: fixedGenerations.provider,
        descriptorGeneration: fixedGenerations.descriptor,
        issuedAt: issuedAt,
        expiresAt: expiresAt,
        bookmarkDigestSHA256: SHA256.hash(bookmark),
        bookmark: bookmark,
        escrowMarker: .escrowed,
        grantMAC: []
    ).sealed(installationRoot: fixedRoot, challenge: challenge)
}

@Suite("Grant envelope authentication and one-use consumption")
struct GrantEnvelopeTests {

    private func authority(_ scratch: ConvergenceScratch, now: UInt64 = 1_020) -> MigrationGrantAuthority {
        MigrationGrantAuthority(
            journal: LeaseConsumptionJournal(fileURL: scratch.url.appendingPathComponent("grant.journal")),
            clock: fixedClock(now)
        )
    }

    @Test("the grant HKDF domain is new and distinct from every prior domain")
    func domainDistinct() {
        let existing = [
            ServingProfile.mootx01.descriptorDomain, ServingProfile.mootx01.sessionDomain,
            ServingProfile.mootx01.authDomain, HandoverLease.leaseDomain,
            MigrationReceipt.receiptDomain,
        ]
        #expect(MigrationGrantEnvelope.grantDomain == "MOOTX01-MIGRATION-GRANT-v1")
        #expect(!existing.contains(MigrationGrantEnvelope.grantDomain))
    }

    @Test("the grant key is challenge-bound: a different challenge fails the MAC")
    func challengeBinding() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let challenge = makeChallenge()
        let envelope = makeEnvelope(challenge: challenge)
        #expect(envelope.verifyMAC(installationRoot: fixedRoot, challenge: challenge))
        let otherChallenge = MigrationChallenge(
            challengeIdentifier: challenge.challengeIdentifier,
            providerInstance: challenge.providerInstance,
            candidateClass: challenge.candidateClass,
            nonce: [UInt8](repeating: 0x22, count: 32),
            issuedAt: challenge.issuedAt, expiresAt: challenge.expiresAt,
            credentialGeneration: challenge.credentialGeneration,
            providerGeneration: challenge.providerGeneration,
            descriptorGeneration: challenge.descriptorGeneration
        )
        #expect(!envelope.verifyMAC(installationRoot: fixedRoot, challenge: otherChallenge))
        #expect(throws: DaemonProviderError.grantInvalid(.badMAC)) {
            _ = try authority(scratch).consume(
                envelope, installationRoot: fixedRoot, challenge: otherChallenge,
                currentGenerations: fixedGenerations
            )
        }
    }

    @Test("a tampered field fails the MAC before any other gate")
    func tamperFailsClosed() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let challenge = makeChallenge()
        var envelope = makeEnvelope(challenge: challenge)
        envelope.grantMAC[0] ^= 0xFF
        #expect(throws: DaemonProviderError.grantInvalid(.badMAC)) {
            _ = try authority(scratch).consume(
                envelope, installationRoot: fixedRoot, challenge: challenge,
                currentGenerations: fixedGenerations
            )
        }
    }

    @Test("an expired grant refuses")
    func expiry() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let challenge = makeChallenge()
        let envelope = makeEnvelope(challenge: challenge)
        #expect(throws: DaemonProviderError.grantInvalid(.expired)) {
            _ = try authority(scratch, now: envelope.expiresAt + 1).consume(
                envelope, installationRoot: fixedRoot, challenge: challenge,
                currentGenerations: fixedGenerations
            )
        }
    }

    @Test("a wrong provider instance refuses as binding mismatch")
    func wrongInstance() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let challenge = makeChallenge()
        let envelope = makeEnvelope(challenge: challenge, instance: otherInstance)
        #expect(throws: DaemonProviderError.grantInvalid(.bindingMismatch)) {
            _ = try authority(scratch).consume(
                envelope, installationRoot: fixedRoot, challenge: challenge,
                currentGenerations: fixedGenerations
            )
        }
    }

    @Test("a wrong candidate class refuses as binding mismatch")
    func wrongCandidate() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let challenge = makeChallenge()
        let envelope = makeEnvelope(challenge: challenge, candidateClass: .community)
        #expect(throws: DaemonProviderError.grantInvalid(.bindingMismatch)) {
            _ = try authority(scratch).consume(
                envelope, installationRoot: fixedRoot, challenge: challenge,
                currentGenerations: fixedGenerations
            )
        }
    }

    @Test("a stale credential generation refuses (rotation burns grants)")
    func staleCredential() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let challenge = makeChallenge()
        let envelope = makeEnvelope(challenge: challenge, credential: fixedGenerations.credential - 1)
        #expect(throws: DaemonProviderError.grantInvalid(.staleGeneration)) {
            _ = try authority(scratch).consume(
                envelope, installationRoot: fixedRoot, challenge: challenge,
                currentGenerations: fixedGenerations
            )
        }
    }

    @Test("consume is one-use: the journal record is durable BEFORE resolution and replay refuses")
    func journalFirstAndReplay() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let challenge = makeChallenge()
        let envelope = makeEnvelope(challenge: challenge)
        let grants = authority(scratch)
        let consumed = try grants.consume(
            envelope, installationRoot: fixedRoot, challenge: challenge,
            currentGenerations: fixedGenerations
        )
        #expect(consumed.bookmark == envelope.bookmark)
        // The durable record exists (journal-first): the identifier is on disk.
        let journal = LeaseConsumptionJournal(fileURL: scratch.url.appendingPathComponent("grant.journal"))
        #expect(try journal.contains(envelope.grantIdentifier))
        // Replay refuses.
        #expect(throws: DaemonProviderError.grantInvalid(.consumed)) {
            _ = try grants.consume(
                envelope, installationRoot: fixedRoot, challenge: challenge,
                currentGenerations: fixedGenerations
            )
        }
    }

    @Test("concurrent consumers resolve one migration grant exactly once")
    func concurrentGrantSingleUse() async throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let challenge = makeChallenge()
        let envelope = makeEnvelope(challenge: challenge)
        let grants = authority(scratch)

        let outcomes = await withTaskGroup(of: Int.self, returning: [Int].self) { group in
            for _ in 0..<64 {
                group.addTask {
                    await Task.yield()
                    do {
                        _ = try grants.consume(
                            envelope, installationRoot: fixedRoot, challenge: challenge,
                            currentGenerations: fixedGenerations
                        )
                        return 1
                    } catch DaemonProviderError.grantInvalid(.consumed) {
                        return 0
                    } catch {
                        return -1
                    }
                }
            }
            var values: [Int] = []
            for await value in group { values.append(value) }
            return values
        }

        #expect(outcomes.filter { $0 == 1 }.count == 1)
        #expect(outcomes.filter { $0 == 0 }.count == 63)
        #expect(!outcomes.contains(-1))
    }

    @Test("an unanswerable journal fails closed, never passes")
    func journalUnavailable() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        // A symlinked journal is an aliased one-use record: unanswerable.
        let real = scratch.url.appendingPathComponent("elsewhere")
        FileManager.default.createFile(atPath: real.path, contents: Data("x\n".utf8))
        let journalURL = scratch.url.appendingPathComponent("grant.journal")
        try FileManager.default.createSymbolicLink(at: journalURL, withDestinationURL: real)
        let grants = MigrationGrantAuthority(
            journal: LeaseConsumptionJournal(fileURL: journalURL), clock: fixedClock(1_020)
        )
        let challenge = makeChallenge()
        let envelope = makeEnvelope(challenge: challenge)
        #expect(throws: DaemonProviderError.grantInvalid(.journalUnavailable)) {
            _ = try grants.consume(
                envelope, installationRoot: fixedRoot, challenge: challenge,
                currentGenerations: fixedGenerations
            )
        }
    }

    @Test("the challenge wire form round-trips strictly")
    func challengeRoundTrip() {
        let challenge = makeChallenge()
        let data = challenge.encoded()
        #expect(MigrationChallenge.decode(data) == challenge)
        var object = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] ?? [:]
        object["extra"] = "field"
        let widened = try? JSONSerialization.data(withJSONObject: object)
        #expect(MigrationChallenge.decode(widened ?? Data()) == nil)
    }

    @Test("the durable form round-trips and refuses a wrong key set or oversize record")
    func strictEncoding() {
        let challenge = makeChallenge()
        let envelope = makeEnvelope(challenge: challenge)
        let data = envelope.encoded()
        #expect(!data.isEmpty)
        #expect(MigrationGrantEnvelope.decode(data) == envelope)
        // Wrong key set refuses.
        var object = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] ?? [:]
        object["extra"] = "field"
        let widened = try? JSONSerialization.data(withJSONObject: object)
        #expect(MigrationGrantEnvelope.decode(widened ?? Data()) == nil)
        // Oversize refuses (byte cap).
        var big = envelope
        big.bookmark = [UInt8](repeating: 0x5A, count: MigrationGrantEnvelope.maxEnvelopeBytes)
        #expect(MigrationGrantEnvelope.decode(big.sealed(installationRoot: fixedRoot, challenge: challenge).encoded()) == nil)
    }
}
