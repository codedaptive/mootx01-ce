// BackupRecordPublishTests+RenamePublish.swift (integration group)
//
// F1 V1 to V6 of the backup record write: when the hard link is unsupported, the temp is
// published by a no-replace rename; EEXIST and other link errors try no rename; the production
// rename refuses an entry at the record name; a rename that is unsupported too refuses with
// `noAtomicPublish`; a rename EIO is `failed(EIO)`. Fenced behind MOOTX01_HARNESS_KEYFILE; the run
// command is in BackupRecordPublishTests.swift. The mover-only helpers (renameExcl,
// RecordNameOccupant, FileIdentity, RenameRecorder) live in this file alone.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// The production no-replace rename on Darwin: renamex_np with RENAME_EXCL,
/// which fails with EEXIST on any entry at `final`. Returns 0 or errno.
private func renameExcl(_ temp: String, _ final: String) -> Int32 {
    renamex_np(temp, final, UInt32(RENAME_EXCL)) == 0 ? 0 : errno
}

/// The two entries V4 plants at the record name before a link that fails with
/// EPERM: a regular record, or a dangling link. Both must survive the refusal.
enum RecordNameOccupant: CaseIterable, CustomTestStringConvertible {
    case regularRecord, danglingLink
    var testDescription: String { self == .regularRecord ? "regular record" : "dangling link" }
}

/// The identity of a file: device and inode. A rename keeps it; a copy written in
/// place gets a new inode, so equal identities show the temp itself was moved.
private struct FileIdentity: Equatable {
    let device: dev_t
    let inode: ino_t
}

/// The identity of the entry at `path`, links not followed; nil when nothing is there.
private func fileIdentity(_ path: String) -> FileIdentity? {
    var info = stat()
    guard lstat(path, &info) == 0 else { return nil }
    return FileIdentity(device: info.st_dev, inode: info.st_ino)
}

/// Records each call of the `renameNoReplace` seam, and either forwards it to the
/// production rename (`renameExcl`) or returns a fixed errno.
///
/// When forwarding, it also lstat's the staged temp just before the real rename
/// (`stagedIdentity`), and after a rename that succeeded it plants a sentinel
/// file at the temp's old path (`sentinelPath`). A caller that unlinked the temp
/// path after the rename, as if the rename had not consumed it, would remove the
/// sentinel.
private final class RenameRecorder {
    private(set) var calls: [(temp: String, final: String)] = []
    /// The temp's identity just before the forwarded rename.
    private(set) var stagedIdentity: FileIdentity?
    /// The sentinel planted at the temp's old path after a forwarded rename succeeded.
    private(set) var sentinelPath: String?
    private let injected: Int32?

    /// `injected` nil forwards each call to the production rename.
    init(injecting injected: Int32? = nil) { self.injected = injected }

    func rename(_ temp: String, _ final: String) -> Int32 {
        calls.append((temp, final))
        if let injected { return injected }
        stagedIdentity = fileIdentity(temp)
        let code = renameExcl(temp, final)
        if code == 0 {
            let fd = open(temp, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW, 0o600)
            #expect(fd >= 0, "the sentinel is created at the consumed temp path")
            if fd >= 0 {
                _ = Darwin.close(fd)
                sentinelPath = temp
            }
        }
        return code
    }
}

extension BackupRecordPublishTests {
    // MARK: F1: the no-replace rename when the link is unsupported

    /// V1: a link the filesystem cannot make (EPERM, EXDEV, ENOTSUP, EOPNOTSUPP)
    /// is followed by one no-replace rename of the temp to the record name. The
    /// record is a regular file with one link, holding the bytes given, at 0600,
    /// and it is the staged temp itself: its (device, inode) is the one the
    /// recorder saw on the temp just before the rename, which a copy written in
    /// place would not have. The rename consumed the temp, so nothing unlinks the
    /// temp path afterwards: the sentinel the recorder planted there after the
    /// rename survives, and the folder holds the record and that sentinel only.
    @Test("F1 V1 a link failing with EPERM, EXDEV, ENOTSUP or EOPNOTSUPP publishes by no-replace rename",
          arguments: [PublishInjectedErrno.eperm, .exdev, .enotsup, .eopnotsupp])
    func renamePublishesOnUnsupportedLink(_ injected: PublishInjectedErrno) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        var bytes = randomKey()
        bytes.append(contentsOf: Array(s.keyDir.path.utf8))
        let recorder = RenameRecorder()
        var linkTemp: String?

        let outcome = Migrator.writeBackupRecordFile(
            bytes, inFolder: s.backupFolder, recordName: name,
            publish: { temp, _ in
                linkTemp = temp
                return injected.code
            },
            renameNoReplace: recorder.rename)

        #expect(outcome == .written)
        try #require(recorder.calls.count == 1, "the rename runs exactly once")
        let call = recorder.calls[0]
        #expect(call.temp == linkTemp, "the rename moves the temp the link was given")
        let tempName = URL(fileURLWithPath: call.temp).lastPathComponent
        #expect(isRecordTemp(tempName, record: name))
        #expect(call.final == s.recordURL.path)

        let staged = try #require(recorder.stagedIdentity, "the temp existed before the rename")
        #expect(fileIdentity(s.recordURL.path) == staged,
                "the record is the staged temp moved by rename, not a copy written in place")
        let sentinel = try #require(recorder.sentinelPath, "the sentinel was planted")
        #expect(entryExists(URL(fileURLWithPath: sentinel)),
                "nothing unlinked the consumed temp path after the rename")
        #expect(try entryNames(s.backupFolder) == [tempName, name].sorted(),
                "the record and the sentinel only")
        #expect(try Data(contentsOf: s.recordURL) == bytes)
        #expect(mode(s.recordURL) == 0o600)
        #expect(entryFileType(s.recordURL) == S_IFREG)
        #expect(linkCount(s.recordURL) == 1)
    }

    /// V2: EEXIST from the link means an entry already holds the name: `exists`,
    /// and no rename is tried. Nothing is planted at the name, so the absence of a
    /// record also shows no other path wrote one. No temp is left.
    @Test("F1 V2 a link failing with EEXIST is exists; no rename is tried")
    func linkExistsTriesNoRename() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        let recorder = RenameRecorder()

        let outcome = Migrator.writeBackupRecordFile(
            randomKey(), inFolder: s.backupFolder, recordName: name,
            publish: { _, _ in EEXIST },
            renameNoReplace: recorder.rename)

        #expect(outcome == .exists)
        #expect(recorder.calls.isEmpty, "no rename after EEXIST")
        #expect(!entryExists(s.recordURL))
        #expect(try entryNames(s.backupFolder).isEmpty, "no temp is left")
    }

    /// V3: any other link errno (EACCES, EIO) is `failed` with that errno, and no
    /// rename is tried: the link was refused for a reason a rename does not escape.
    @Test("F1 V3 a link failing with EACCES or EIO is failed with that errno; no rename is tried",
          arguments: [PublishInjectedErrno.eacces, .eio])
    func otherLinkErrorTriesNoRename(_ injected: PublishInjectedErrno) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        let recorder = RenameRecorder()

        let outcome = Migrator.writeBackupRecordFile(
            randomKey(), inFolder: s.backupFolder, recordName: name,
            publish: { _, _ in injected.code },
            renameNoReplace: recorder.rename)

        #expect(outcome == .failed(injected.code))
        #expect(recorder.calls.isEmpty, "no rename after \(injected.testDescription)")
        #expect(!entryExists(s.recordURL))
        #expect(try entryNames(s.backupFolder).isEmpty, "no temp is left")
    }

    /// V4: the production no-replace rename refuses an entry already at the name.
    /// A regular record keeps its bytes; a dangling link stays a link to the same
    /// target, which is not created. The outcome is `exists`, and no temp is left.
    @Test("F1 V4 the production rename refuses an entry already at the record name and keeps it",
          arguments: RecordNameOccupant.allCases)
    func renameRefusesExistingRecord(_ occupant: RecordNameOccupant) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        let planted = Data("planted record bytes".utf8)
        let target = s.root.appendingPathComponent("nowhere")
        switch occupant {
        case .regularRecord:
            try planted.write(to: s.recordURL)
        case .danglingLink:
            try FileManager.default.createSymbolicLink(at: s.recordURL, withDestinationURL: target)
        }

        // `renameNoReplace` takes its production default.
        let outcome = Migrator.writeBackupRecordFile(
            randomKey(), inFolder: s.backupFolder, recordName: name,
            publish: { _, _ in EPERM })

        #expect(outcome == .exists)
        #expect(try entryNames(s.backupFolder) == [name], "no temp is left")
        switch occupant {
        case .regularRecord:
            #expect(entryFileType(s.recordURL) == S_IFREG)
            #expect(try Data(contentsOf: s.recordURL) == planted)
        case .danglingLink:
            #expect(entryFileType(s.recordURL) == S_IFLNK)
            #expect(try FileManager.default.destinationOfSymbolicLink(atPath: s.recordURL.path)
                == target.path)
            #expect(!entryExists(target), "the link target was not created")
        }
    }

    /// V5: when the folder can hold neither a hard link nor a no-replace rename
    /// (the rename fails with ENOTSUP, EOPNOTSUPP, EINVAL or ENOSYS) the write
    /// refuses with `noAtomicPublish(errno)`: nothing at the record name, no temp.
    /// On Darwin ENOTSUP (45) and EOPNOTSUPP (102) are distinct errnos, so each is
    /// a case of its own. Through `writeBackupRecord` the refusal is
    /// `installKeyUnavailable` at the record path whose whole detail is the pinned
    /// phrase over that errno's OS text.
    @Test("F1 V5 a rename failing with ENOTSUP, EOPNOTSUPP, EINVAL or ENOSYS refuses: noAtomicPublish and the pinned phrase",
          arguments: [PublishInjectedErrno.enotsup, .eopnotsupp, .einval, .enosys])
    func refusesWithoutAnAtomicPublish(_ injected: PublishInjectedErrno) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        let recorder = RenameRecorder(injecting: injected.code)

        let outcome = Migrator.writeBackupRecordFile(
            randomKey(), inFolder: s.backupFolder, recordName: name,
            publish: { _, _ in EPERM },
            renameNoReplace: recorder.rename)

        #expect(outcome == .noAtomicPublish(injected.code))
        #expect(recorder.calls.count == 1)
        #expect(!entryExists(s.recordURL))
        #expect(try entryNames(s.backupFolder).isEmpty, "no temp is left")

        let expected = MigrationError.installKeyUnavailable(
            path: s.recordURL.path,
            detail: Migrator.InstallKeyPhrase.backupLinksUnsupported(
                Migrator.osErrorText(code: injected.code)))
        #expect(throws: expected) {
            try Migrator.writeBackupRecord(
                randomKey(), for: s.keyDir, backup: s.backup,
                publish: { _, _ in EPERM },
                renameNoReplace: { _, _ in injected.code })
        }
        #expect(try entryNames(s.backupFolder).isEmpty, "no record and no temp after the entry point")
    }

    /// V6: a rename that fails with an errno outside the unsupported set (EIO) is
    /// `failed(EIO)`, not a refusal; through `writeBackupRecord` it is the `write
    /// the key backup:` detail. Nothing at the record name, no temp.
    @Test("F1 V6 a rename failing with EIO is failed(EIO), not a refusal")
    func renameIOErrorIsFailed() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        let recorder = RenameRecorder(injecting: EIO)

        let outcome = Migrator.writeBackupRecordFile(
            randomKey(), inFolder: s.backupFolder, recordName: name,
            publish: { _, _ in EPERM },
            renameNoReplace: recorder.rename)

        #expect(outcome == .failed(EIO))
        #expect(recorder.calls.count == 1)
        #expect(!entryExists(s.recordURL))
        #expect(try entryNames(s.backupFolder).isEmpty, "no temp is left")

        let expected = MigrationError.installKeyUnavailable(
            path: s.recordURL.path,
            detail: "write the key backup: \(Migrator.osErrorText(code: EIO))")
        #expect(throws: expected) {
            try Migrator.writeBackupRecord(
                randomKey(), for: s.keyDir, backup: s.backup,
                publish: { _, _ in EPERM },
                renameNoReplace: { _, _ in EIO })
        }
        #expect(try entryNames(s.backupFolder).isEmpty, "no record and no temp after the entry point")
    }
}

#endif
