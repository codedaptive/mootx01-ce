// SSCFactsColumnCryptoTests+TableAware.swift
// SSCFactsColumnCryptoTests: table-aware protection of subject, kg_facts and the write paths.

import Testing
import Foundation
import CryptoKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension SSCFactsColumnCryptoTests {

    // MARK: - Table-aware protection

    /// `kg_facts` declares its own
    /// `subject` column — the subject term of an S-P-O triple, not a
    /// content summary — and has no `keyID` column at all. A by-name seam
    /// would seal it and stamp a keyID, producing an INSERT that names a
    /// column the table does not have. This fails against any
    /// implementation that filters by column name alone.
    @Test("kg_facts.subject is never sealed and never gains a keyID")
    func kgFactsSubjectUntouched() throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let fact: [String: TypedValue] = [
            "id": .text("f1"),
            "subject": .text("Ada Lovelace"),
            "predicate": .text("worked_on"),
            "object": .text("Analytical Engine"),
        ]
        let out = try encryptedForWrite(fact, table: "kg_facts", config: config)
        // Byte-identical to the input: no sealing, no keyID stamp.
        #expect(out == fact)
        #expect(out["keyID"] == nil)
        // A read of the same row is equally untouched.
        #expect(try decryptedForRead(fact, table: "kg_facts", config: config) == fact)
    }

    /// The invariant guard must not fire for a table it does not protect.
    /// Before the table filter it would have rejected every KG fact write
    /// on an encrypting estate, because `subject` carried plaintext and the
    /// row has no keyID to satisfy the guard.
    @Test("the invariant guard does not fire for kg_facts")
    func invariantSparesKGFacts() throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        try assertContentKeyIDInvariant(
            ["id": .text("f1"), "subject": .text("Ada Lovelace")],
            table: "kg_facts",
            config: config)
    }

    @Test("encryptedForWrite seals subject alongside content and ssc_facts")
    func sealsSubjectWithContent() throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let values: [String: TypedValue] = [
            "id": .text("d1"),
            "content": .text("original body"),
            "ssc_facts": .text("kind: hobby, entity: painting"),
            "subject": .text("a summary of the body"),
        ]
        let sealed = try encryptedForWrite(values, table: "drawers", config: config)
        for column in ["content", "ssc_facts", "subject"] {
            guard case .blob = sealed[column] else {
                Issue.record("\(column) was not sealed"); return
            }
        }
        #expect(sealed["keyID"] == .text(config.keyIdentifier!))
    }

    /// The subject's provenance columns are metadata about how a subject was
    /// produced, not the subject text — they stay readable so the recall path
    /// can decide whether a subject needs regenerating without holding a key.
    @Test("subject provenance columns stay plaintext")
    func subjectProvenanceStaysPlaintext() throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let sealed = try encryptedForWrite(
            [
                "content": .text("body"),
                "subject": .text("a summary"),
                "subject_pipeline_version": .text("2.1.0"),
                "subject_at": .text("2026-08-03T10:00:00Z"),
            ],
            table: "drawers", config: config)
        #expect(sealed["subject_pipeline_version"] == .text("2.1.0"))
        #expect(sealed["subject_at"] == .text("2026-08-03T10:00:00Z"))
        guard case .blob = sealed["subject"] else {
            Issue.record("subject was not sealed"); return
        }
    }

    @Test("invariant guard refuses plaintext subject with no keyID on drawers")
    func invariantRefusesPlaintextSubject() throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        #expect(throws: (any Error).self) {
            try assertContentKeyIDInvariant(
                ["id": .text("d1"), "subject": .text("leaked summary")],
                table: "drawers",
                config: config)
        }
        // Empty-string subject is the erasure exemption, same as content.
        try assertContentKeyIDInvariant(
            ["id": .text("d1"), "subject": .text("")],
            table: "drawers",
            config: config)
    }

    @Test("plaintext and FullDatabase estates pass subject through untouched")
    func subjectUntouchedOutsideRowCrypto() throws {
        let values: [String: TypedValue] = ["subject": .text("a summary")]
        for mode in [EstateEncryptionConfig.plaintext, EstateEncryptionConfig(.fullDatabase)] {
            let out = try encryptedForWrite(values, table: "drawers", config: mode)
            #expect(out["subject"] == .text("a summary"))
            #expect(out["keyID"] == nil)
            #expect(try decryptedForRead(values, table: "drawers", config: mode) == values)
        }
    }

    /// A subject-only UPDATE is the subjecting write path's shape. It must
    /// seal, stamp keyID, and round-trip back to the original text.
    @Test("subject-only UPDATE seals as a blob, stamps keyID, and round-trips")
    func updateRowsSealsSubject() async throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let url = freshDBURL()
        let storage = try makeStorage(config, at: url)
        try await storage.open(schema: makeSchema())

        _ = try await storage.rowStore.insert(
            table: "drawers",
            values: ["id": .text("d1"), "content": .text("original body")])

        let updated = try await storage.rowStore.update(
            table: "drawers",
            values: ["subject": .text("a summary of the body")],
            where: .eq(Column(table: "drawers", name: "id"), .text("d1")))
        #expect(updated == 1)

        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text("d1")))
        #expect(rows.first?["subject"] == .text("a summary of the body"))

        // At-rest check through a keyless open: the decrypt seam no-ops, so
        // what the file actually holds is visible.
        let rawStorage = try makeStorage(.plaintext, at: url)
        try await rawStorage.open(schema: makeSchema())
        let rawRows = try await rawStorage.rowStore.query(
            table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text("d1")))
        guard case .blob = rawRows.first?["subject"] else {
            Issue.record("subject stored as plaintext at rest after updateRows"); return
        }
        #expect(rawRows.first?["keyID"] == .text(config.keyIdentifier!))
    }

    /// A capture-time INSERT seals all three protected columns at once.
    @Test("capture-time write seals content, ssc_facts, and subject")
    func insertSealsAllThree() async throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let url = freshDBURL()
        let storage = try makeStorage(config, at: url)
        try await storage.open(schema: makeSchema())

        _ = try await storage.rowStore.insert(
            table: "drawers",
            values: [
                "id": .text("d1"),
                "content": .text("original body"),
                "ssc_facts": .text("kind: hobby, entity: painting"),
                "subject": .text("a summary"),
            ])

        let rawStorage = try makeStorage(.plaintext, at: url)
        try await rawStorage.open(schema: makeSchema())
        let raw = try await rawStorage.rowStore.query(
            table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text("d1")))
        for column in ["content", "ssc_facts", "subject"] {
            guard case .blob = raw.first?[column] else {
                Issue.record("\(column) stored as plaintext at rest"); return
            }
        }
    }

    /// The structured projection reads `subject` but does not ask for
    /// `keyID` — the seam needs the key identifier to open the value, so the
    /// backend selects it and strips it back out. Without that, `subject`
    /// would come back as raw ciphertext bytes and decode as absent.
    @Test("a projection that reads subject but omits keyID still decrypts")
    func projectedReadDecryptsSubject() async throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let url = freshDBURL()
        let storage = try makeStorage(config, at: url)
        try await storage.open(schema: makeSchema())

        _ = try await storage.rowStore.insert(
            table: "drawers",
            values: [
                "id": .text("d1"),
                "content": .text("original body"),
                "subject": .text("a summary of the body"),
            ])

        // The no-blob projection shape: subject rides it, keyID does not.
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text("d1")),
            orderBy: [], limit: nil, offset: nil,
            columns: ["id", "subject"])
        #expect(rows.first?["subject"] == .text("a summary of the body"))
        // The projection contract is unchanged: the borrowed keyID is gone
        // and the omitted content column never appears.
        #expect(rows.first?["keyID"] == nil)
        #expect(rows.first?["content"] == nil)
    }

    @Test("erasure UPDATE (content = empty) still passes on an encrypting estate")
    func updateRowsErasureStillPasses() async throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let url = freshDBURL()
        let storage = try makeStorage(config, at: url)
        try await storage.open(schema: makeSchema())

        _ = try await storage.rowStore.insert(
            table: "drawers",
            values: ["id": .text("d1"), "content": .text("body"), "ssc_facts": .text("kind: hobby, entity: painting")])

        // The expunge scrub shape: zero content, NULL the representation.
        let updated = try await storage.rowStore.update(
            table: "drawers",
            values: ["content": .text(""), "ssc_facts": .null],
            where: .eq(Column(table: "drawers", name: "id"), .text("d1")))
        #expect(updated == 1)

        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text("d1")))
        // Empty content stays plaintext-empty (the invariant's erasure
        // exemption); ssc_facts is gone.
        #expect(rows.first?["content"] == .text(""))
        #expect(rows.first?["ssc_facts"] == nil || rows.first?["ssc_facts"] == .null)
    }
}
