// ManifestValidationTests.swift
//
// Tests for SyncManifest.validateEncryptedColumns rejection rules: sync-reserved
// (moot_sync_*) columns and _ck_* side tables cannot be declared encrypted.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import ConvergenceKit
@testable import ConvergenceKitCloudKit

// MARK: - SyncManifest validation

@Suite("SyncManifest — validateEncryptedColumns")
struct ManifestValidationTests {

    private func manifest(encryptedContentColumns: [String: Set<String>]) -> SyncManifest {
        SyncManifest(
            kitID: "TestKit",
            schemaVersion: 1,
            zoneIdentifier: "TestZone",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id")],
            encryptedContentColumns: encryptedContentColumns
        )
    }

    @Test("valid declaration passes validation")
    func validDeclarationPasses() throws {
        let m = manifest(encryptedContentColumns: ["items": ["content", "body"]])
        #expect(throws: Never.self) { try m.validateEncryptedColumns() }
    }

    @Test("empty declaration passes validation")
    func emptyDeclarationPasses() throws {
        let m = manifest(encryptedContentColumns: [:])
        #expect(throws: Never.self) { try m.validateEncryptedColumns() }
    }

    @Test("moot_sync_* column is rejected")
    func syncPrefixColumnRejected() throws {
        let m = manifest(encryptedContentColumns: ["items": [SyncMetadataField.hlc]])
        #expect(throws: SyncError.self) { try m.validateEncryptedColumns() }
    }

    @Test("_ck_* table is rejected")
    func ckPrefixTableRejected() throws {
        let m = manifest(encryptedContentColumns: ["_ck_registry_table": ["device_uuid"]])
        #expect(throws: SyncError.self) { try m.validateEncryptedColumns() }
    }

    @Test("registry table rejected even with valid-looking column names")
    func registryTableAlwaysRejected() throws {
        let m = manifest(encryptedContentColumns: ["_ck_side_table": ["epoch"]])
        #expect(throws: SyncError.self) { try m.validateEncryptedColumns() }
    }
}
