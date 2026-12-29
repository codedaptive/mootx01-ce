// One suite's tests (288 lines): the test rule keeps one suite under 300 lines in one file.
import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// Shared lease fixtures: HandoverSupport.swift.

// MARK: - Lease custody and the eight-step handover

@Suite("Handover lease custody (Perkins P9)")
struct HandoverLeaseTests {

    @Test("an issued lease is sealed, expiring, and bound")
    func issueShape() {
        let scratch = ScratchDirectory()
        let clock = FixedClock(2_000_000_000)
        let authority = makeLeaseAuthority(scratch: scratch, clock: clock)
        let lease = issuedLease(authority: authority)
        #expect(lease.issuedAt == 2_000_000_000)
        #expect(lease.expiresAt == 2_000_000_000 + HandoverLease.leaseLifetime)
        #expect(lease.nonce.count == 32)
        #expect(lease.leaseMAC.count == FirstPartyAuthProtocol.macByteCount)
        #expect(lease.verifyMAC(installationRoot: leaseRoot))
        #expect(lease.credentialGeneration == 1)
        #expect(lease.providerGeneration == 2)
        #expect(lease.descriptorGeneration == 3)
    }

    @Test("the lease key is domain-separated from every descriptor-ladder key")
    func leaseKeyDistinct() {
        let leaseKey = HandoverLease.leaseKey(installationRoot: leaseRoot)
        #expect(leaseKey != FirstPartyAuthProtocol.descriptorKey(installationRoot: leaseRoot, profile: .mootx01))
        #expect(leaseKey.count == 32)
    }

    @Test("tampering with any bound field breaks the MAC")
    func tamperBreaksMAC() {
        let scratch = ScratchDirectory()
        let authority = makeLeaseAuthority(scratch: scratch)
        let lease = issuedLease(authority: authority)

        var wrongEstate = lease
        wrongEstate = HandoverLease(
            leaseIdentifier: lease.leaseIdentifier, estateIdentifier: UUID(),
            estateSchemaVersion: lease.estateSchemaVersion,
            sourceInstance: lease.sourceInstance, targetInstance: lease.targetInstance,
            sourceIdentity: lease.sourceIdentity, targetIdentity: lease.targetIdentity,
            credentialGeneration: lease.credentialGeneration,
            providerGeneration: lease.providerGeneration,
            descriptorGeneration: lease.descriptorGeneration,
            issuedAt: lease.issuedAt, expiresAt: lease.expiresAt,
            nonce: lease.nonce, leaseMAC: lease.leaseMAC
        )
        #expect(!wrongEstate.verifyMAC(installationRoot: leaseRoot))

        var laterExpiry = lease
        laterExpiry = HandoverLease(
            leaseIdentifier: lease.leaseIdentifier, estateIdentifier: lease.estateIdentifier,
            estateSchemaVersion: lease.estateSchemaVersion,
            sourceInstance: lease.sourceInstance, targetInstance: lease.targetInstance,
            sourceIdentity: lease.sourceIdentity, targetIdentity: lease.targetIdentity,
            credentialGeneration: lease.credentialGeneration,
            providerGeneration: lease.providerGeneration,
            descriptorGeneration: lease.descriptorGeneration,
            issuedAt: lease.issuedAt, expiresAt: lease.expiresAt + 3600,
            nonce: lease.nonce, leaseMAC: lease.leaseMAC
        )
        #expect(!laterExpiry.verifyMAC(installationRoot: leaseRoot))

        var wrongMAC = lease
        wrongMAC.leaseMAC[0] ^= 0x01
        #expect(!wrongMAC.verifyMAC(installationRoot: leaseRoot))
    }

    @Test("the durable record round-trips and refuses malformed input")
    func encodeDecode() {
        let scratch = ScratchDirectory()
        let authority = makeLeaseAuthority(scratch: scratch)
        let lease = issuedLease(authority: authority)
        #expect(HandoverLease.decode(lease.encoded()) == lease)
        #expect(HandoverLease.decode(Data("nope".utf8)) == nil)
        #expect(HandoverLease.decode(Data()) == nil)
    }

    @Test("a valid lease consumes exactly once; the journal survives a crash")
    func singleUse() throws {
        let scratch = ScratchDirectory()
        let authority = makeLeaseAuthority(scratch: scratch)
        let lease = issuedLease(authority: authority)
        let proof = try authority.consume(
            lease, installationRoot: leaseRoot, asTarget: targetIdentity,
            targetInstance: targetInstance, currentGenerations: leaseGenerations
        )
        #expect(proof == leaseEstate)

        // Second consumption refuses.
        #expect(throws: DaemonProviderError.leaseInvalid(.consumed)) {
            _ = try authority.consume(
                lease, installationRoot: leaseRoot, asTarget: targetIdentity,
                targetInstance: targetInstance, currentGenerations: leaseGenerations
            )
        }

        // "Crash": a brand-new authority over the same journal file — the
        // durable record, not process memory, is what enforces single use.
        let reborn = makeLeaseAuthority(scratch: scratch)
        #expect(throws: DaemonProviderError.leaseInvalid(.consumed)) {
            _ = try reborn.consume(
                lease, installationRoot: leaseRoot, asTarget: targetIdentity,
                targetInstance: targetInstance, currentGenerations: leaseGenerations
            )
        }
    }

    @Test("concurrent consumers resolve one lease exactly once")
    func concurrentSingleUse() async throws {
        let scratch = ScratchDirectory()
        let authority = makeLeaseAuthority(scratch: scratch)
        let lease = issuedLease(authority: authority)

        let outcomes = await withTaskGroup(of: Int.self, returning: [Int].self) { group in
            for _ in 0..<64 {
                group.addTask {
                    await Task.yield()
                    do {
                        _ = try authority.consume(
                            lease, installationRoot: leaseRoot, asTarget: targetIdentity,
                            targetInstance: targetInstance, currentGenerations: leaseGenerations
                        )
                        return 1
                    } catch DaemonProviderError.leaseInvalid(.consumed) {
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

        let journalText = try String(
            contentsOf: scratch.url.appendingPathComponent("lease.journal"),
            encoding: .utf8
        )
        #expect(journalText.split(separator: "\n").count == 1)
    }

    @Test("an expired lease refuses on the injected clock")
    func expiry() {
        let scratch = ScratchDirectory()
        let clock = FixedClock(3_000_000_000)
        let authority = makeLeaseAuthority(scratch: scratch, clock: clock)
        let lease = issuedLease(authority: authority)
        clock.advance(by: HandoverLease.leaseLifetime + 1)
        #expect(throws: DaemonProviderError.leaseInvalid(.expired)) {
            _ = try authority.consume(
                lease, installationRoot: leaseRoot, asTarget: targetIdentity,
                targetInstance: targetInstance, currentGenerations: leaseGenerations
            )
        }
    }

    @Test("a forged MAC refuses before anything else")
    func forgedMAC() {
        let scratch = ScratchDirectory()
        let authority = makeLeaseAuthority(scratch: scratch)
        var lease = issuedLease(authority: authority)
        lease.leaseMAC = [UInt8](repeating: 0xAA, count: 32)
        #expect(throws: DaemonProviderError.leaseInvalid(.badMAC)) {
            _ = try authority.consume(
                lease, installationRoot: leaseRoot, asTarget: targetIdentity,
                targetInstance: targetInstance, currentGenerations: leaseGenerations
            )
        }
    }

    @Test("binding refuses a wrong consumer identity or instance")
    func bindingMismatch() {
        let scratch = ScratchDirectory()
        let authority = makeLeaseAuthority(scratch: scratch)
        let lease = issuedLease(authority: authority)
        #expect(throws: DaemonProviderError.leaseInvalid(.bindingMismatch)) {
            _ = try authority.consume(
                lease, installationRoot: leaseRoot,
                asTarget: sourceIdentity, // wrong identity: the source itself
                targetInstance: targetInstance, currentGenerations: leaseGenerations
            )
        }
        #expect(throws: DaemonProviderError.leaseInvalid(.bindingMismatch)) {
            _ = try authority.consume(
                lease, installationRoot: leaseRoot, asTarget: targetIdentity,
                targetInstance: UUID(), // wrong instance
                currentGenerations: leaseGenerations
            )
        }
    }

    @Test("a stale generation refuses — rotation and republication burn leases")
    func staleGenerations() {
        let scratch = ScratchDirectory()
        let authority = makeLeaseAuthority(scratch: scratch)
        let lease = issuedLease(authority: authority)
        let rotated = ProviderGenerations(credential: 2, provider: 2, descriptor: 3)
        #expect(throws: DaemonProviderError.leaseInvalid(.staleGeneration)) {
            _ = try authority.consume(
                lease, installationRoot: leaseRoot, asTarget: targetIdentity,
                targetInstance: targetInstance, currentGenerations: rotated
            )
        }
    }

    @Test("an unreadable journal fails closed — never resolves the lease")
    func journalUnreadable() throws {
        let scratch = ScratchDirectory()
        let journalURL = scratch.url.appendingPathComponent("lease.journal")
        try Data("x\n".utf8).write(to: journalURL)
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: journalURL.path)
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: journalURL.path) }
        let authority = makeLeaseAuthority(scratch: scratch)
        let lease = issuedLease(authority: authority)
        #expect(throws: DaemonProviderError.leaseInvalid(.journalUnavailable)) {
            _ = try authority.consume(
                lease, installationRoot: leaseRoot, asTarget: targetIdentity,
                targetInstance: targetInstance, currentGenerations: leaseGenerations
            )
        }
    }

    @Test("a hard-linked journal fails closed — an aliased one-use record answers nothing")
    func journalHardLinkRefused() throws {
        let scratch = ScratchDirectory()
        let journalURL = scratch.url.appendingPathComponent("lease.journal")
        try Data("x\n".utf8).write(to: journalURL)
        try FileManager.default.linkItem(at: journalURL, to: scratch.url.appendingPathComponent("alias"))
        let journal = LeaseConsumptionJournal(fileURL: journalURL)
        #expect(throws: DaemonProviderError.leaseInvalid(.journalUnavailable)) {
            _ = try journal.contains(UUID())
        }
        #expect(throws: DaemonProviderError.leaseInvalid(.journalUnavailable)) {
            try journal.recordConsumption(UUID())
        }
    }

    @Test("a FIFO where the journal should be fails closed")
    func journalFIFORefused() throws {
        let scratch = ScratchDirectory()
        let journalURL = scratch.url.appendingPathComponent("lease.journal")
        guard mkfifo(journalURL.path, 0o600) == 0 else {
            Issue.record("mkfifo failed with errno \(errno)")
            return
        }
        // Hold the FIFO open O_RDWR so the journal's O_RDONLY open cannot
        // park waiting for a writer; the fstat S_ISREG gate is then what
        // refuses it.
        let keepAlive = open(journalURL.path, O_RDWR | O_NONBLOCK)
        #expect(keepAlive >= 0)
        defer { close(keepAlive) }
        let journal = LeaseConsumptionJournal(fileURL: journalURL)
        #expect(throws: DaemonProviderError.leaseInvalid(.journalUnavailable)) {
            _ = try journal.contains(UUID())
        }
    }

    @Test("the consumption record is durable BEFORE the lease resolves")
    func journalFirst() throws {
        let scratch = ScratchDirectory()
        let journal = LeaseConsumptionJournal(fileURL: scratch.url.appendingPathComponent("lease.journal"))
        let authority = LeaseAuthority(
            journal: journal, clock: FixedClock().closure, randomBytes: SeededRandom().closure
        )
        let lease = issuedLease(authority: authority)
        _ = try authority.consume(
            lease, installationRoot: leaseRoot, asTarget: targetIdentity,
            targetInstance: targetInstance, currentGenerations: leaseGenerations
        )
        // The journal contains the record — and would have even if the caller
        // had crashed immediately after consume returned, because the append
        // and fsync happen inside consume, before its return value exists.
        #expect(try journal.contains(lease.leaseIdentifier))
    }
}
