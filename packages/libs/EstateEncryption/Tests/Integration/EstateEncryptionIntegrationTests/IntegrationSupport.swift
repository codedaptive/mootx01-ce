// IntegrationSupport.swift
//
// The fixtures the integration tests share: the estate name, key and planted bytes, the lstat
// probes, the recording trash seam and the swap fixture, used by more than one of the
// EncryptingDirGuardTests files. A helper one file uses stays private in that file. Internal to
// this test target.

import EstateEncryption
import EstateEncryptionTestSupport
import Foundation

/// The canonical estate name every vector uses.
let estateName = "estate.sqlite"

/// A 32-byte key for the migrations in the EncryptingDirGuardTests files. The guard refuses before the key is read. The
/// migrations that reach the export (T7, the extra vector) take a key of the required length.
let testKey = Data(repeating: 0x42, count: 32)

/// The bytes of a regular stale file that stands in for a copy an interrupted run left behind.
let staleBytes = Data("stale copy from an interrupted run".utf8)

/// True when `path` is a regular file by lstat and its contents are `bytes`. A link to a regular
/// file does not count, because the removal would have unlinked the link rather than the file.
func regularFileHoldsBytes(_ path: String, _ bytes: Data) -> Bool {
    var info = stat()
    guard lstat(path, &info) == 0, (info.st_mode & S_IFMT) == S_IFREG else { return false }
    return (try? Data(contentsOf: URL(fileURLWithPath: path))) == bytes
}

/// The inode number of the entry at `path` by lstat, or nil when nothing is there. A directory
/// the swap replaced would have a different inode, so W1 compares it before and after the swap.
func lstatInode(_ path: String) -> ino_t? {
    var info = stat()
    guard lstat(path, &info) == 0 else { return nil }
    return info.st_ino
}

/// A trash seam that records each path it is handed and keeps the item where it is. A call shows
/// in `recordedPaths`, so a swap that trashed a file where it should not have is caught.
final class TrashRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var paths: [String] = []

    /// Every path handed to the seam so far, in order. An empty list means the seam was never called.
    var recordedPaths: [String] {
        lock.withLock { paths }
    }

    /// The seam to hand to `swapInEncryptedCopyReporting`.
    var control: EstateEncryptionMigrator.TrashItem {
        return { url in
            self.record(url.path)
            return url
        }
    }

    private func record(_ path: String) {
        lock.withLock { paths.append(path) }
    }
}

/// The three names the guard and the swap share, as the suffix each carries on the estate name:
/// the swap's aside name, and the sidelined `-wal` and `-shm` siblings.
let swapNameSuffixes = [".pre-encryption", ".pre-encryption-wal", ".pre-encryption-shm"]

/// The plaintext original's bytes, as they sit at the canonical path before a swap.
let originalBytes = Data("plaintext original at the canonical path before the swap".utf8)

/// The bytes of the plaintext `-wal` sibling of the original.
let walSiblingBytes = Data("plaintext wal sibling of the original".utf8)

/// The bytes of the plaintext `-shm` sibling of the original.
let shmSiblingBytes = Data("plaintext shm sibling of the original".utf8)

/// The bytes of the encrypted copy that a swap moves onto the canonical path.
let encryptedCopyBytes = Data("encrypted copy that must land on the canonical path".utf8)

/// Plants the swap fixture in `dir`: the plaintext original `estate.sqlite` with `originalBytes`,
/// its `-wal` and `-shm` siblings with their bytes, and the encrypted copy at
/// `estate.sqlite.encrypting` with `encryptedCopyBytes`. All are regular files. Both siblings are
/// always planted, so a test that needs one absent removes it, as W1 does for a sibling that
/// becomes a directory and the R-243 tests do for the sibling they leave out. The swap checks each
/// sidelined name whether or not the estate has that sibling, and moves only a sibling that exists.
func plantSwapFixture(in dir: URL) throws {
    try originalBytes.write(to: dir.appendingPathComponent(estateName))
    try walSiblingBytes.write(to: dir.appendingPathComponent(estateName + "-wal"))
    try shmSiblingBytes.write(to: dir.appendingPathComponent(estateName + "-shm"))
    try encryptedCopyBytes.write(to: dir.appendingPathComponent("estate.sqlite.encrypting"))
}

/// The exact cause the reporting swap gives for a directory at the sidelined name
/// `<estate><suffix>`, where `suffix` is `.pre-encryption-wal` or `.pre-encryption-shm` (R-243
/// item 2). It names the sidelined path, never the estate's sibling, and carries no OS error text,
/// so the two ports print the same bytes.
func sidelinedDirectoryCause(forSuffix suffix: String, in dir: URL) -> String {
    "could not clear \(dir.appendingPathComponent(estateName + suffix).path): it is a directory"
}

/// A fresh scratch directory outside any estate's folder, holding a real directory `target` with
/// `inner`. A symbolic link to `target` is a link to a directory the swap must not follow. The
/// caller removes `root`.
func makeOutsideTarget() throws -> (root: URL, target: URL) {
    let root = try makeScratchDirectory()
    try plantDirectory(at: root.appendingPathComponent("target", isDirectory: true))
    return (root: root, target: root.appendingPathComponent("target", isDirectory: true))
}
