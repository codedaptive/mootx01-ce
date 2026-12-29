// PreEncryptionOrphanTests+ZeroLengthAndLinks.swift
//
// The R-93 pre-encryption orphan guard, ruling 1: a zero-length canonical file is no
// estate, and a symbolic link at the canonical path is followed (T13 to T15, T20, T21).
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

extension PreEncryptionOrphanTests {

    /// T13 (R-93 ruling 1): a zero-length regular file at the canonical path is not an estate.
    /// The check treats it as no estate at the canonical path, so the aside decides, as it does
    /// when nothing is there. With the aside beside it the check refuses, naming the aside, and
    /// the listing is unchanged. T14 is the same file with no aside, which passes.
    @Test("T13: a zero-length canonical file with the aside present refuses, names the aside, and creates nothing")
    func t13ZeroLengthCanonicalWithAsideRefuses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(Data(), canonicalName, in: dir)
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

    /// T14 (R-93 ruling 1): a zero-length canonical file with no aside is not an orphan. The
    /// refusal needs the aside, so with nothing beside the file the check passes.
    @Test("T14: a zero-length canonical file with no aside passes")
    func t14ZeroLengthCanonicalAlonePasses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(Data(), canonicalName, in: dir)

        try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
    }

    /// T15 (R-93 ruling 1, link follow): a symbolic link to a zero-length regular file at the
    /// canonical path is that file for this check. The probe follows the link, finds a zero-length
    /// regular file, and so the aside decides, as T13 shows for the file itself. With the aside
    /// beside it the check refuses, naming the aside, and the listing is unchanged.
    @Test("T15: a symbolic link to a zero-length canonical file with the aside present refuses, names the aside, and creates nothing")
    func t15SymlinkToZeroLengthCanonicalWithAsideRefuses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(Data(), "zero-target.sqlite", in: dir)
        try FileManager.default.createSymbolicLink(
            at: estate(in: dir),
            withDestinationURL: dir.appendingPathComponent("zero-target.sqlite"))
        try plant(plaintextHead, asideName, in: dir)
        let before = try listing(of: dir)
        #expect(before == [canonicalName, asideName, "zero-target.sqlite"])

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

    /// T20 (R-93 ruling 1, link follow): a symbolic link to a non-empty regular file at the
    /// canonical path is that file for this check. The probe follows the link and finds bytes, so
    /// the entry is an estate and the check passes with the aside beside it. T2 pins the same
    /// answer for the regular file itself. This vector is the link to a non-empty target, which no
    /// other vector pins. The listing is unchanged.
    @Test("T20: a symbolic link to a non-empty file at the canonical path passes")
    func t20SymlinkToNonEmptyCanonicalPasses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(Data(repeating: 0xA5, count: 32), "full-target.sqlite", in: dir)
        try FileManager.default.createSymbolicLink(
            at: estate(in: dir),
            withDestinationURL: dir.appendingPathComponent("full-target.sqlite"))
        try plant(plaintextHead, asideName, in: dir)
        let before = try listing(of: dir)
        #expect(before == [canonicalName, asideName, "full-target.sqlite"])

        try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
        #expect(try listing(of: dir) == before)
    }

    /// T21 (R-93 ruling 1, link follow): the canonical name is a symbolic link loop, with
    /// `estate.sqlite` pointing at `loop-b` and `loop-b` pointing back. The probe follows the chain
    /// and fails with ELOOP, not ENOENT, so the canonical entry is not proven absent and the check
    /// passes, as T8 does for ENOTDIR. The aside is planted beside the loop, so the pass is a real
    /// discrimination: an implementation that treated ELOOP as absent would refuse here.
    @Test("T21: a symbolic link loop at the canonical path passes")
    func t21SymlinkLoopCanonicalPasses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let loopB = dir.appendingPathComponent("loop-b")
        try FileManager.default.createSymbolicLink(at: estate(in: dir), withDestinationURL: loopB)
        try FileManager.default.createSymbolicLink(at: loopB, withDestinationURL: estate(in: dir))
        try plant(plaintextHead, asideName, in: dir)
        let before = try listing(of: dir)
        #expect(before == [canonicalName, asideName, "loop-b"])

        try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
        #expect(try listing(of: dir) == before)
    }
}
