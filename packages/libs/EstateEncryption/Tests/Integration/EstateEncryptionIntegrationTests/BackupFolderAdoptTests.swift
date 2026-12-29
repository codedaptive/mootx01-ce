#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("Backup folder create meets EEXIST (8.6 step 4)")
struct BackupFolderAdoptTests {

    @Test("a folder only the owner can reach is adopted without a chmod")
    func adoptsOwnerOnlyFolder() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }

        let folder = try Migrator.ensureBackupFolder(s.backup, makeDirectory: { path, _ in
            #expect(mkdir(path, 0o700) == 0)
            #expect(chmod(path, 0o500) == 0)
            return EEXIST
        })

        #expect(folder == s.backupFolder)
        #expect(mode(s.backupFolder) == 0o500)
    }

    @Test("a folder others can reach, or a file, is refused with the check's error",
          arguments: [
            ("folder 0755", true),
            ("regular file", false),
          ])
    func refusesUnsafeEntry(_ name: String, _ plantFolder: Bool) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let path = s.backupFolder.path
        let expected = plantFolder
            ? "the key backup folder has mode 755 and other users can reach it; "
                + "run `chmod 700 \(path)` and start again"
            : "the key backup location is not a directory (links are not followed); "
                + "move it aside, or replace it with a folder only you can reach "
                + "(`chmod 700 \(path)`), and start again"

        #expect(throws: MigrationError.installKeyUnavailable(path: path, detail: expected)) {
            _ = try Migrator.ensureBackupFolder(s.backup, makeDirectory: { path, _ in
                if plantFolder {
                    #expect(mkdir(path, 0o700) == 0)
                    #expect(chmod(path, 0o755) == 0)
                } else {
                    #expect(FileManager.default.createFile(atPath: path, contents: Data()))
                }
                return EEXIST
            })
        }
    }

    @Test("an entry gone again throws the create's own EEXIST error")
    func goneAgainThrowsCreateError() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        var calls = 0

        #expect(throws: MigrationError.installKeyUnavailable(
            path: s.backupFolder.path,
            detail: "create the key backup folder: File exists (os error 17)")) {
            _ = try Migrator.ensureBackupFolder(s.backup, makeDirectory: { _, _ in
                calls += 1
                return EEXIST
            })
        }
        #expect(calls == 1)
        #expect(!FileManager.default.fileExists(atPath: s.backupFolder.path))
    }
}

#endif
