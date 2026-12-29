#if MOOTX01_HARNESS_KEYFILE
import Dispatch
import Foundation
import Synchronization
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

@Suite("Concurrent first creates share a backup folder")
struct BackupFolderConcurrentCreateTests {
    @Test("All callers adopt the folder and publish a record", arguments: 0..<5)
    func concurrentCreateAdoptsBackupFolder(round: Int) throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let directories = (0..<32).map {
            scratch.keyDir.appendingPathComponent("caller-\($0)", isDirectory: true)
        }
        for directory in directories {
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: false)
        }
        let errors = Mutex<[String]>([])
        DispatchQueue.concurrentPerform(iterations: directories.count) { index in
            do {
                try EstateEncryptionMigrator.createInstallKey(
                    inDirectory: directories[index], backup: scratch.backup)
            } catch {
                errors.withLock { $0.append("caller \(index): \(error)") }
            }
        }
        let failures = errors.withLock { $0 }
        #expect(failures.isEmpty, "round \(round): \(failures)")
        #expect(isRealDirectory(scratch.backupFolder.path))
        #expect(mode(scratch.backupFolder) == 0o700)
        #expect(try entryNames(scratch.backupFolder).count == 32)
    }
}
#endif
