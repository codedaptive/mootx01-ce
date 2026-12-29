import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// GeometryNormalizationTests §8 to §10: the permissions and Data Protection class of the sibling
// and of the normalized estate file.

extension GeometryNormalizationTests {
    // MARK: - §8 Post-swap attributes (macOS only)

    @Test("Post-swap file has 0600 permissions and acceptable Data Protection class (macOS only)")
    func postSwapPermissionsAndDataProtection() async throws {
        #if !os(macOS)
        throw XCTSkip("File-attribute assertions are macOS-only")
        #else
        let url = TestScratch.directory
            .appendingPathComponent("glk-geo-attrs-\(UUID().uuidString).sqlite3")
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }

        let (_, _, storage) = try await makeGeometryEstate(at: url, rowCount: 3)
        _ = try await GeometryNormalizationCapsule.run(storage: storage, admission: mintSchemaUpgradeAdmission())

        let attrs = try FileManager.default.attributesOfItem(atPath: url.path)

        // 1. POSIX permissions: 0600 (owner read/write only).
        let perms = (attrs[.posixPermissions] as? Int) ?? -1
        #expect(perms == 0o600,
                "normalized file must have 0600; got \(String(format: "%o", max(0, perms)))")

        // 2. Data Protection class: completeUntilFirstUserAuthentication is the target.
        //    On a dev machine without the entitlement the attribute may be nil or .none.
        if let protection = attrs[.protectionKey] as? FileProtectionType {
            let acceptable: Set<FileProtectionType> = [
                .completeUntilFirstUserAuthentication, .complete, .none
            ]
            #expect(acceptable.contains(protection),
                    "protection class must be acceptable; got \(protection)")
        }
        #endif
    }

    // MARK: - §9 Sibling has 0600 permissions while it exists

    @Test("Sibling has 0600 permissions while it exists, before ATTACH")
    func siblingHas0600PermissionsWhileItExists() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-geo-sib0600-\(UUID().uuidString).sqlite3")
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }

        let (_, _, storage) = try await makeGeometryEstate(at: url, rowCount: 3)

        // Capture the sibling's POSIX permissions at the exact moment it exists —
        // between createFile(0600) and the ATTACH. The hook fires on the actor's
        // executor synchronously, so the test resumes only after this closure returns.
        // @unchecked Sendable box: the hook runs on the normalizing task, and the hook
        // completes before the await resumes, so the test reads the box only after it is written.
        // The hook is process-global; see the suite comment in GeometryNormalizationTests.swift for why
        // this suite is serialized.
        final class CapturedPerms: @unchecked Sendable { var value: Int = -1 }
        let captured = CapturedPerms()
        _geometryNormalizationTestHookAfterSiblingCreation = { @Sendable siblingURL in
            captured.value = (try? FileManager.default.attributesOfItem(atPath: siblingURL.path))
                .flatMap { $0[.posixPermissions] as? Int } ?? -1
        }
        defer { _geometryNormalizationTestHookAfterSiblingCreation = nil }

        _ = try await GeometryNormalizationCapsule.run(storage: storage, admission: mintSchemaUpgradeAdmission())

        #expect(captured.value == 0o600,
                "sibling must be 0600 at creation; got \(String(format: "%o", max(0, captured.value)))")
    }

    // MARK: - §10 Estate file is 0600 after successful normalization

    @Test("Estate file is 0600 after successful normalization")
    func estateIs0600AfterNormalization() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-geo-final0600-\(UUID().uuidString).sqlite3")
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }

        let (_, _, storage) = try await makeGeometryEstate(at: url, rowCount: 3)
        _ = try await GeometryNormalizationCapsule.run(storage: storage, admission: mintSchemaUpgradeAdmission())

        let attrs = try FileManager.default.attributesOfItem(atPath: url.path)
        let perms = (attrs[.posixPermissions] as? Int) ?? -1
        // Verifies the 0600 pass in reopenAfterGeometrySwap() is not accidentally
        // removed — asserting the final file guards the existing belt-and-braces pass.
        #expect(perms == 0o600,
                "normalized estate must be 0600; got \(String(format: "%o", max(0, perms)))")
    }
}
