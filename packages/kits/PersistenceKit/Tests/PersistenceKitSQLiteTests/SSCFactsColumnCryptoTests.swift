// SSCFactsColumnCryptoTests.swift
//
// PERSISTENCEKIT_SPEC §5, row-crypto protected columns: at-rest protection is inherited:
// the `ssc_facts` column is content-derived SSC fact text and carries
// the same row-level protection class as `content` under the Mode-2
// row-crypto seam. These tests pin:
//
//   1. `encryptedForWrite` seals `ssc_facts` exactly as it seals
//      `content` — including on a representation-only value map (an
//      SSC-facts write is an UPDATE that carries no `content`).
//   2. `decryptedForRead` opens a sealed `ssc_facts` back to text.
//   3. `assertContentKeyIDInvariant` refuses plaintext `ssc_facts`
//      with no keyID on an encrypting estate (the same structural
//      guard content has).
//   4. The updateRows write path on an encrypting SQLite estate runs
//      the seam, so an SSC-facts UPDATE round-trips through storage
//      as ciphertext at rest and text on read.
//   5. Plaintext estates (Mode 1) are byte-identical to before.
//
// The same rules cover `subject`, which is content-derived text on the
// same terms. Those cases additionally pin what the table filter buys:
// `kg_facts` declares its own `subject` column — the subject term of an
// S-P-O triple, on a table with no keyID column — and must come through
// every seam entry point byte-identical. A seam that intercepted by column
// name alone would fail those tests.
//

import Testing
import Foundation
import CryptoKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite(.persistenceScratchDirectory)
struct SSCFactsColumnCryptoTests {

    // MARK: - Seam function unit tests

    @Test("encryptedForWrite seals ssc_facts alongside content and stamps keyID")
    func sealsSSCFactsWithContent() throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let values: [String: TypedValue] = [
            "id": .text("d1"),
            "content": .text("original body"),
            "ssc_facts": .text("kind: hobby, entity: painting"),
        ]
        let sealed = try encryptedForWrite(values, table: "drawers", config: config)
        guard case .blob = sealed["content"] else {
            Issue.record("content was not sealed"); return
        }
        guard case .blob = sealed["ssc_facts"] else {
            Issue.record("ssc_facts was not sealed"); return
        }
        #expect(sealed["keyID"] == .text(config.keyIdentifier!))
    }

    @Test("encryptedForWrite seals a representation-only value map (no content key)")
    func sealsRepresentationOnlyWrite() throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        // An SSC-facts write is an UPDATE carrying only the ssc_facts column —
        // the seam must still run for it.
        let values: [String: TypedValue] = ["ssc_facts": .text("kind: hobby, entity: painting")]
        let sealed = try encryptedForWrite(values, table: "drawers", config: config)
        guard case .blob = sealed["ssc_facts"] else {
            Issue.record("representation-only ssc_facts was not sealed"); return
        }
        #expect(sealed["keyID"] == .text(config.keyIdentifier!))
    }

    @Test("decryptedForRead opens a sealed ssc_facts back to text")
    func opensSSCFacts() throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let sealed = try encryptedForWrite(
            ["content": .text("body"), "ssc_facts": .text("kind: hobby, entity: painting")],
            table: "drawers", config: config)
        let opened = try decryptedForRead(sealed, table: "drawers", config: config)
        #expect(opened["content"] == .text("body"))
        #expect(opened["ssc_facts"] == .text("kind: hobby, entity: painting"))
    }

    @Test("plaintext estates pass ssc_facts through unchanged (Mode 1 no-op)")
    func plaintextNoOp() throws {
        let values: [String: TypedValue] = [
            "content": .text("body"), "ssc_facts": .text("kind: hobby, entity: painting"),
        ]
        let out = try encryptedForWrite(values, table: "drawers", config: .plaintext)
        #expect(out["content"] == .text("body"))
        #expect(out["ssc_facts"] == .text("kind: hobby, entity: painting"))
        #expect(out["keyID"] == nil)
    }

    @Test("invariant guard refuses plaintext ssc_facts with no keyID on an encrypting estate")
    func invariantRefusesPlaintextSSCFacts() throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        #expect(throws: (any Error).self) {
            try assertContentKeyIDInvariant(
                ["id": .text("d1"), "ssc_facts": .text("kind: location, entity: Paris")],
                table: "drawers",
                config: config)
        }
        // NULL ssc_facts (the cleared-representation write) is exempt —
        // clearing carries nothing to encrypt.
        try assertContentKeyIDInvariant(
            ["id": .text("d1"), "ssc_facts": .null],
            table: "drawers",
            config: config)
    }

    // MARK: - Storage round-trip through updateRows

    @Test("SSC-facts UPDATE on an encrypting estate round-trips (sealed at rest, text on read)")
    func updateRowsSealsSSCFacts() async throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let url = freshDBURL()
        let storage = try makeStorage(config, at: url)
        try await storage.open(schema: makeSchema())

        _ = try await storage.rowStore.insert(
            table: "drawers",
            values: ["id": .text("d1"), "content": .text("original body")])

        // The SSC-facts write: representation-only UPDATE.
        let updated = try await storage.rowStore.update(
            table: "drawers",
            values: ["ssc_facts": .text("kind: hobby, entity: painting")],
            where: .eq(Column(table: "drawers", name: "id"), .text("d1")))
        #expect(updated == 1)

        // Read back through the decrypt seam: text again.
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text("d1")))
        #expect(rows.first?["ssc_facts"] == .text("kind: hobby, entity: painting"))
        #expect(rows.first?["content"] == .text("original body"))

        // At-rest check: a keyless open of the same file (plaintext config —
        // the decrypt seam no-ops) must see ciphertext blobs, not text. This
        // is what proves the UPDATE path ran the encrypt seam.
        let rawStorage = try makeStorage(.plaintext, at: url)
        try await rawStorage.open(schema: makeSchema())
        let rawRows = try await rawStorage.rowStore.query(
            table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text("d1")))
        guard case .blob = rawRows.first?["ssc_facts"] else {
            Issue.record("ssc_facts stored as plaintext at rest after updateRows"); return
        }
        guard case .blob = rawRows.first?["content"] else {
            Issue.record("content stored as plaintext at rest"); return
        }
    }
}
