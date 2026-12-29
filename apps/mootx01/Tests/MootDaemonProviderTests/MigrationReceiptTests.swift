import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// Estate convergence adversarial matrix: migration receipt integrity.
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.
// Shared fixtures: EstateConvergenceSupport.swift.

// MARK: - Receipt integrity

@Suite("Migration receipt — MACed, idempotent, stale flag first-class")
struct MigrationReceiptTests {

    private func makeReceipt(state: MigrationReceipt.State, staleAccepted: Bool = false) -> MigrationReceipt {
        MigrationReceipt(
            transactionIdentifier: UUID(uuidString: "EEEEEEEE-0000-4000-8000-000000000001")!,
            state: state,
            sourceClass: .sandboxedPro,
            sourceDigestHex: "aa", destinationDigestHex: "aa",
            estateIdentifier: estateA, schemaVersion: 4,
            keyTransition: .escrowedExistingKey,
            credentialGeneration: 3, providerGeneration: 5, descriptorGeneration: 7,
            grantDigestHex: "bb", backupDigestHex: "aa",
            staleAccepted: staleAccepted,
            stagedAt: 2_000, finalizedAt: state == .staged ? 0 : 2_001,
            receiptMAC: []
        ).sealed(installationRoot: fixedRoot)
    }

    @Test("the receipt MAC round-trips and tampering refuses")
    func macRoundTrip() {
        let receipt = makeReceipt(state: .committed)
        #expect(receipt.verifyMAC(installationRoot: fixedRoot))
        var tampered = receipt
        tampered.receiptMAC[0] ^= 0x01
        #expect(!tampered.verifyMAC(installationRoot: fixedRoot))
        let decoded = MigrationReceipt.decode(receipt.encoded())
        #expect(decoded == receipt)
    }

    @Test("staleAccepted is a first-class boolean bound into the MAC")
    func staleFlagBound() {
        let honest = makeReceipt(state: .committed, staleAccepted: true)
        #expect(honest.verifyMAC(installationRoot: fixedRoot))
        // Flipping the flag without resealing fails the MAC.
        var flipped = honest
        flipped.staleAccepted = false
        #expect(!flipped.verifyMAC(installationRoot: fixedRoot))
        // The wire form carries a genuine JSON boolean.
        let object = (try? JSONSerialization.jsonObject(with: honest.encoded())) as? [String: Any]
        #expect(object?["staleAccepted"] as? Bool == true)
    }

    @Test("the store reads back what it wrote and fails closed on a torn record")
    func storeRoundTrip() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let handle = try ProviderLock.acquire(at: scratch.url.appendingPathComponent("l"))
        defer { handle.release() }
        let store = MigrationReceiptStore(fileURL: scratch.url.appendingPathComponent("receipt.json"))
        #expect(try store.load() == nil)
        let receipt = makeReceipt(state: .staged)
        try store.write(receipt, lockProof: handle.proof)
        #expect(try store.load() == receipt)
        // Torn bytes refuse rather than answering.
        try Data("not json".utf8).write(to: scratch.url.appendingPathComponent("receipt.json"))
        #expect(throws: DaemonProviderError.migrationFault(.receiptUnreadable)) {
            _ = try store.load()
        }
    }
}
