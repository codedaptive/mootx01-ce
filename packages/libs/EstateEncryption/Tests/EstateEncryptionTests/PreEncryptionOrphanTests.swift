// PreEncryptionOrphanTests.swift
//
// The R-93 pre-encryption orphan guard, `EstateEncryptionMigrator.checkPreEncryptionOrphan(at:)`,
// checked through its public name. A missing canonical `estate.sqlite` beside an existing
// `estate.sqlite.pre-encryption` is the plaintext original that a swap sidelined and did not
// bring back. Opening that estate would create a new one at the canonical path, so the check
// refuses and names the aside as the recovery file.
//
// Vectors T1 to T22 and B1 to B11 and B13 to B15 are the cross-port contract, identical in the
// Swift port and the Rust port (`estate_encryption::check_pre_encryption_orphan` and its guard-only
// aside builder). B12 is Rust only (raw non-UTF-8 bytes), so the Swift port has no B12. Each guard
// test builds one directory, runs the check on the canonical path,
// and asserts either a pass (the call returns) or the refusal and its `recovery` path. The answer
// turns on the canonical entry (absent, a zero-length regular file, or any other entry) and on the
// one aside name `estate.sqlite.pre-encryption`. The `-wal` and `-shm` siblings of the aside are
// never consulted (R-92 filter discipline). The check is read-only, so the refusal vectors also
// assert the directory listing is unchanged. The builder vectors call
// `preEncryptionAsidePath(for:)` directly and need no directory. The relative builder vectors
// depend on the working directory, which no test changes.
//
// T10 and T11 are in PreEncryptionOrphanTests+Message.swift, the zero-length and
// link-follow vectors (T13 to T15, T20, T21) in PreEncryptionOrphanTests+ZeroLengthAndLinks.swift,
// and the path-form and builder vectors (T12, T16 to T19, T22, B) in
// PreEncryptionOrphanTests+PathForms.swift.
//
// Runs in the default lane. The file is not behind MOOTX01_HARNESS_KEYFILE:
//
//   make test-one DIR=packages/libs/EstateEncryption SWIFT_TEST_ARGS="--filter PreEncryptionOrphanTests"
//
// Every guard test works in a fresh temporary directory and removes it on exit.

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("Pre-encryption orphan guard (R-93, contract T1 to T22, B1 to B11 and B13 to B15)")
struct PreEncryptionOrphanTests {

    /// T1: an aside with no canonical file refuses. The refusal names the aside as the
    /// recovery file, and the listing is unchanged: nothing is created at the canonical path.
    @Test("T1: an aside alone refuses, names the aside, and creates nothing")
    func t01OrphanAsideAloneRefuses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(plaintextHead, asideName, in: dir)
        let before = try listing(of: dir)
        #expect(before == [asideName])

        let error = #expect(throws: MigrationError.self) {
            try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
        }
        guard case let .preEncryptionOrphan(recovery) = error else {
            Issue.record("expected preEncryptionOrphan, got \(String(describing: error))")
            return
        }
        #expect(recovery == asidePath(in: dir))
        #expect(try listing(of: dir) == before)
    }

    /// T2: the aside beside a canonical estate is the state a finished swap leaves, not an
    /// orphan. The canonical file holds bytes here (non-empty, ciphertext-shaped). A zero-length
    /// canonical file is not a finished estate and refuses with the aside (T13), so this vector
    /// is the non-empty half of that split. The call returning without a throw is the pass.
    @Test("T2: an aside beside a canonical estate passes")
    func t02AsideWithCanonicalPresentPasses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(Data(repeating: 0xA5, count: 32), canonicalName, in: dir)
        try plant(plaintextHead, asideName, in: dir)

        try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
    }

    /// T3: an empty directory holds neither file, so the check passes. The classifier still
    /// reports `absent` for the path, as it does without the check.
    @Test("T3: neither file present passes, and the estate is absent")
    func t03NeitherPresentPasses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }

        try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
        #expect(Migrator.detectEstateFileState(at: estate(in: dir)) == .absent)
        #expect(
            try listing(of: dir).isEmpty,
            "the check must not create anything in an empty directory")
    }

    /// T4: the aside's `-wal` and `-shm` siblings are never consulted. Alone they do not
    /// refuse, because only `estate.sqlite.pre-encryption` itself is the aside.
    @Test("T4: -wal and -shm siblings of the aside alone pass")
    func t04WalShmSiblingAlonePasses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(Data(repeating: 0, count: 32), "estate.sqlite.pre-encryption-wal", in: dir)
        try plant(Data(repeating: 0, count: 32), "estate.sqlite.pre-encryption-shm", in: dir)

        try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
    }

    /// T5: a dangling symlink at the aside name is still an entry, so it refuses. The check
    /// does not follow the link, so the missing target has no bearing on the answer. The
    /// listing is unchanged: the link is not replaced and nothing is created at the canonical path.
    @Test("T5: a dangling symlink at the aside refuses, names the aside, and creates nothing")
    func t05DanglingSymlinkAsideRefuses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try FileManager.default.createSymbolicLink(
            at: dir.appendingPathComponent(asideName),
            withDestinationURL: dir.appendingPathComponent("missing-target.sqlite"))
        let before = try listing(of: dir)
        #expect(before == [asideName])

        let error = #expect(throws: MigrationError.self) {
            try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
        }
        guard case let .preEncryptionOrphan(recovery) = error else {
            Issue.record("expected preEncryptionOrphan, got \(String(describing: error))")
            return
        }
        #expect(recovery == asidePath(in: dir))
        #expect(try listing(of: dir) == before)
    }

    /// T6: a dangling symbolic link at the canonical path names no estate. The probe follows the
    /// link, finds no target, and gets ENOENT, so the canonical entry is absent and the aside
    /// decides. The aside is present, so the check refuses. An open through the link would create
    /// the missing target as a new estate, which is what the guard forbids. The listing is unchanged.
    @Test("T6: a dangling symlink at the canonical path with the aside present refuses, names the aside, and creates nothing")
    func t06DanglingSymlinkCanonicalWithAsideRefuses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try FileManager.default.createSymbolicLink(
            at: estate(in: dir),
            withDestinationURL: dir.appendingPathComponent("missing-target.sqlite"))
        try plant(plaintextHead, asideName, in: dir)
        let before = try listing(of: dir)
        #expect(before == [canonicalName, asideName])

        let error = #expect(throws: MigrationError.self) {
            try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
        }
        guard case let .preEncryptionOrphan(recovery) = error else {
            Issue.record("expected preEncryptionOrphan, got \(String(describing: error))")
            return
        }
        #expect(recovery == asidePath(in: dir))
        #expect(try listing(of: dir) == before)
    }

    /// T7: a real directory at the canonical path is an entry, so its stat succeeds. A directory
    /// is not a regular file, so the check passes even with the aside beside it.
    @Test("T7: a directory at the canonical path passes")
    func t07DirectoryCanonicalPasses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try FileManager.default.createDirectory(
            at: estate(in: dir), withIntermediateDirectories: false)
        try plant(plaintextHead, asideName, in: dir)

        try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
    }

    /// T8: the canonical path runs through a regular file, so its stat fails with ENOTDIR.
    /// That is not ENOENT, so the canonical entry is not proven absent and the check passes.
    /// The aside is not planted here: an implementation that treated ENOTDIR as absent would
    /// lstat the aside, fail the same way, and refuse. The classifier agrees that the path is
    /// `ciphertext`, not `absent`.
    @Test("T8: a canonical stat failure other than not-found passes")
    func t08CanonicalStatErrorPasses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(Data([0x41]), "afile", in: dir)
        let underFile = dir.appendingPathComponent("afile").appendingPathComponent(canonicalName)

        try Migrator.checkPreEncryptionOrphan(at: underFile)
        #expect(Migrator.detectEstateFileState(at: underFile) == .ciphertext)
    }

    /// T9: the canonical name is 250 bytes, so its stat fails with ENOENT. The aside name is
    /// 265 bytes (250 plus `.pre-encryption`), over NAME_MAX of 255, so its lstat fails with
    /// ENAMETOOLONG. The canonical ENOENT hands the decision to the aside, and the aside's
    /// ENAMETOOLONG does not prove it absent, so the check refuses and names the aside.
    @Test("T9: an aside whose lstat fails ENAMETOOLONG refuses")
    func t09AsideLstatErrorRefuses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let longName = String(repeating: "a", count: 250)
        let canonical = dir.appendingPathComponent(longName)
        let asideText = longName + ".pre-encryption"
        let asideURL = dir.appendingPathComponent(asideText)

        // Preconditions: the canonical stat is ENOENT and the aside lstat is some other
        // error. Without both, the test would not exercise the aside branch.
        #expect(asideText.utf8.count == 265, "the aside name must exceed NAME_MAX (255)")
        var canonicalProbe = stat()
        let canonicalStatus = stat(canonical.path, &canonicalProbe)
        let canonicalErrno = errno
        #expect(
            canonicalStatus != 0 && canonicalErrno == ENOENT,
            "the canonical stat must answer ENOENT")
        var asideProbe = stat()
        let asideStatus = lstat(asideURL.path, &asideProbe)
        let asideErrno = errno
        #expect(
            asideStatus != 0 && asideErrno != ENOENT,
            "the aside lstat must fail with something other than ENOENT")
        let before = try listing(of: dir)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.checkPreEncryptionOrphan(at: canonical)
        }
        guard case let .preEncryptionOrphan(recovery) = error else {
            Issue.record("expected preEncryptionOrphan, got \(String(describing: error))")
            return
        }
        #expect(recovery == canonical.path + ".pre-encryption")
        #expect(try listing(of: dir) == before, "the check must not create, rename or remove anything")
    }
}
