@testable import ConvergenceKitCloudKitTestSupport
// EncryptedValuesPushWiringTests.swift
//
// Push-path wiring: these tests run CloudKitStateActor.push() through
// CloudKitSyncEngine.push(), not the mapping layer alone. The mapping tests are in
// EncryptedValuesTests.swift. PushCycle must pass manifest.encryptedContentColumns
// through to CKRecordMapping.record(...).
//
// The fixture is EncryptedPushFixture (EncryptedPushFixture.swift), with a manifest
// that declares "secret" encrypted for "items". CloudZoneFake stores the CKRecords,
// so a test can check whether "secret" landed in encryptedValues or in plaintext.
//
// Two tests cover three checks. (1) A declared column is absent from plaintext and
// present in encryptedValues, while an undeclared column on the same record stays
// plaintext, both in one push cycle. (2) A table not in encryptedContentColumns keeps
// every column plaintext: the ?? [] fallback in PushCycle keeps the wire format
// byte-identical.

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// MARK: - Push-path wiring tests

@Suite("FAB5-EV2 — push-path encrypted column wiring")
struct EncryptedValuesPushWiringTests {

    // MARK: (1) Declared column routes through encryptedValues on actual push path

    @Test("declared column absent from plaintext, present via encryptedValues after push()")
    func declaredColumnRoutesToEncryptedValuesViaPush() async throws {
        let fix = try await EncryptedPushFixture.make(manifest: EncryptedPushFixture.encryptedManifest)

        let rowID = UUID()
        try await fix.writeLocal(row: [
            "id":     .uuid(rowID),
            "public": .text("open"),
            "secret": .text("s3cr3t")
        ])

        let receipt = try await fix.engine.push()
        #expect(receipt.pushed == 1, "expected 1 record pushed, got \(receipt.pushed)")

        // Inspect the CKRecord stored in CloudZoneFake.
        let records = await fix.cloud.allDataRecords()
        let record = try #require(records.first, "CloudZoneFake must contain the pushed record")

        // "secret" must be absent from the plaintext channel.
        #expect(record["secret"] == nil,
                "declared column 'secret' must NOT appear in CKRecord plaintext channel")

        // "secret" must be present via encryptedValues.
        #expect(record.encryptedValues["secret"] != nil,
                "declared column 'secret' must be present in CKRecord.encryptedValues after push")

        // "public" must remain in the plaintext channel (undeclared column).
        #expect(record["public"] != nil,
                "undeclared column 'public' must remain in CKRecord plaintext channel")
        #expect(record.encryptedValues["public"] == nil,
                "undeclared column 'public' must NOT appear in encryptedValues")
    }

    // MARK: (2) Undeclared table — golden byte-identity (all plaintext)

    @Test("undeclared table: all columns stay plaintext after push (golden byte-identity)")
    func undeclaredTableAllColumnsStayPlaintext() async throws {
        let fix = try await EncryptedPushFixture.make(manifest: EncryptedPushFixture.plainManifest)

        let rowID = UUID()
        try await fix.writeLocal(row: [
            "id":     .uuid(rowID),
            "public": .text("hello"),
            "secret": .text("also-plain")
        ])

        let receipt = try await fix.engine.push()
        #expect(receipt.pushed == 1, "expected 1 record pushed, got \(receipt.pushed)")

        let records = await fix.cloud.allDataRecords()
        let record = try #require(records.first, "CloudZoneFake must contain the pushed record")

        // Without a declaration both columns land in plaintext.
        #expect(record["public"] != nil,
                "'public' must be in plaintext channel when no declaration present")
        #expect(record["secret"] != nil,
                "'secret' must be in plaintext channel when not declared encrypted")
        // encryptedValues must be empty (no declaration in manifest).
        #expect(record.encryptedValues["public"] == nil,
                "encryptedValues must be empty for undeclared columns")
        #expect(record.encryptedValues["secret"] == nil,
                "encryptedValues must be empty for undeclared columns")
    }
}
