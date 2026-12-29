#if MOOTX01_HARNESS_KEYFILE

import Foundation
@testable import EstateEncryption
import EstateEncryptionTestSupport

enum MoveRefusal: CaseIterable {
    case toHoldsAnotherKey, toIsForeign, fromIsForeign
}

extension MoveInstallKeyBackupTests {
    func toDirectory(_ scratch: CustodyScratch) -> URL {
        scratch.root.appendingPathComponent("catalog", isDirectory: true)
    }

    func toRecordURL(_ scratch: CustodyScratch) -> URL {
        scratch.backupFolder.appendingPathComponent(
            EstateEncryptionMigrator.installKeyBackupRecordName(forDirectory: toDirectory(scratch)))
    }

    func plantFrom(_ scratch: CustodyScratch, forPath path: String? = nil) throws {
        try plantFromTemp(scratch)
        try scratch.writeRecord(Self.key, forPath: path)
    }

    func plantFromTemp(_ scratch: CustodyScratch) throws {
        try makeBackupFolder(scratch)
        let temp = ".\(scratch.recordURL.lastPathComponent).0123456789abcdef.tmp"
        try Data("partial".utf8).write(to: scratch.backupFolder.appendingPathComponent(temp))
    }

    func backupContents(_ scratch: CustodyScratch) throws -> [String: Data] {
        let names = try FileManager.default.contentsOfDirectory(atPath: scratch.backupFolder.path)
        return try Dictionary(uniqueKeysWithValues: names.map {
            ($0, try Data(contentsOf: scratch.backupFolder.appendingPathComponent($0)))
        })
    }
}

#endif
