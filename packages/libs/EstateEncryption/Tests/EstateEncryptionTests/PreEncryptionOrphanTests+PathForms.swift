// PreEncryptionOrphanTests+PathForms.swift
//
// The R-93 pre-encryption orphan guard: the forms of the canonical path text (T12, T16 to
// T19, T22) and the guard-only aside builder `preEncryptionAsidePath(for:)` (B1 to B11 and
// B13 to B15). The relative vectors depend on the working directory, which no test changes.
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

/// One builder vector: the path text the guard passes in, and the aside that must come back.
/// `expected` is nil where the builder must return no aside.
private struct BuilderVector: Sendable, CustomTestStringConvertible {
    let id: String
    let input: String
    let expected: String?

    var testDescription: String { id }
}

// B1 to B11 and B13 to B15 for `preEncryptionAsidePath(for:)`. The table is identical in the Rust
// port's tests.
// B12 (raw non-UTF-8 bytes, Rust unix only) has no Swift vector: APFS cannot name a file whose
// name is not UTF-8.
private let builderVectors: [BuilderVector] = [
    BuilderVector(id: "B1", input: "/d/estate.sqlite", expected: "/d/estate.sqlite.pre-encryption"),
    BuilderVector(id: "B2", input: "/d/estate.sqlite/", expected: "/d/estate.sqlite.pre-encryption"),
    BuilderVector(id: "B3", input: "/d/estate.sqlite/.", expected: "/d/estate.sqlite.pre-encryption"),
    BuilderVector(id: "B4", input: "/d//estate.sqlite", expected: "/d/estate.sqlite.pre-encryption"),
    BuilderVector(id: "B5", input: "/d/./estate.sqlite", expected: "/d/estate.sqlite.pre-encryption"),
    BuilderVector(
        id: "B6", input: "/d/sub/../estate.sqlite",
        expected: "/d/sub/../estate.sqlite.pre-encryption"),
    BuilderVector(id: "B7", input: "/d/estate.sqlite/..", expected: nil),
    BuilderVector(id: "B8", input: "/d/..", expected: nil),
    BuilderVector(id: "B9", input: "/", expected: nil),
    BuilderVector(id: "B10", input: "", expected: nil),
    // B11, B13 to B15 are relative paths. The builder joins a relative path to the working
    // directory before the component rules, so each expected value starts with that directory.
    // The input is the raw text. `URL(fileURLWithPath:)` would make it absolute first.
    BuilderVector(
        id: "B11", input: "a/estate.sqlite",
        expected: FileManager.default.currentDirectoryPath + "/a/estate.sqlite.pre-encryption"),
    BuilderVector(
        id: "B13", input: "./x",
        expected: FileManager.default.currentDirectoryPath + "/x.pre-encryption"),
    BuilderVector(
        id: "B14", input: "a/../x",
        expected: FileManager.default.currentDirectoryPath + "/a/../x.pre-encryption"),
    BuilderVector(id: "B15", input: "x/..", expected: nil),
]

extension PreEncryptionOrphanTests {

    /// T12: a canonical path written with a trailing `/.` or a trailing `/` names the same
    /// estate as the bare name. With only the aside present, each form refuses, and the
    /// recovery is the aside beside the estate (`<dir>/estate.sqlite.pre-encryption`), not a
    /// name built from the `.` or empty last component. The listing is unchanged.
    @Test("T12: a canonical given with a trailing /. or / refuses, naming the aside")
    func t12DotAndSlashSuffixedCanonicalRefuse() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(plaintextHead, asideName, in: dir)
        let before = try listing(of: dir)

        for suffix in ["/.", "/"] {
            let given = URL(fileURLWithPath: estate(in: dir).path + suffix)
            let error = #expect(throws: MigrationError.self) {
                try Migrator.checkPreEncryptionOrphan(at: given)
            }
            guard case let .preEncryptionOrphan(recovery) = error else {
                Issue.record("canonical \(suffix): expected preEncryptionOrphan, got \(String(describing: error))")
                continue
            }
            #expect(recovery == asidePath(in: dir), "canonical \(suffix): the refusal names the aside")
        }
        #expect(try listing(of: dir) == before)
    }

    /// T16 (R-93 ruling 5): a canonical path with a `.` component names the same estate as the
    /// bare name. The canonical file is absent and the aside sits beside it, so the check refuses.
    /// The recovery is exactly the aside path, with no `/./` in it: the builder drops `.`
    /// components rather than keeping them as text.
    @Test("T16: a canonical path with a . component refuses, naming the aside without the dot")
    func t16DotComponentCanonicalRefusesWithCleanRecovery() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(plaintextHead, asideName, in: dir)
        let before = try listing(of: dir)
        let dotted = URL(fileURLWithPath: dir.path + "/./" + canonicalName)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.checkPreEncryptionOrphan(at: dotted)
        }
        guard case let .preEncryptionOrphan(recovery) = error else {
            Issue.record("expected preEncryptionOrphan, got \(String(describing: error))")
            return
        }
        #expect(recovery == asidePath(in: dir))
        #expect(!recovery.contains("/./"), "the recovery path keeps no /./ component")
        #expect(try listing(of: dir) == before)
    }

    /// T17 (R-93 ruling 5): a symbolic link to a directory is followed by the kernel, not by the
    /// text. `<dir>/link` names `<dir>/real/sub`, so `<dir>/link/../estate.sqlite` names
    /// `<dir>/real/estate.sqlite`, and the aside sits there. The builder keeps the `..` as
    /// written, so the refusal names `<dir>/link/../estate.sqlite.pre-encryption`, which the
    /// kernel resolves to the aside. Textual standardization would name
    /// `<dir>/estate.sqlite.pre-encryption` instead, which does not exist here, so the check
    /// would pass.
    @Test("T17: a canonical through a symlinked directory and .. refuses, naming the kept-.. aside")
    func t17SymlinkedDirectoryDotDotRefusesWithKeptDotDot() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let sub = dir.appendingPathComponent("real", isDirectory: true)
            .appendingPathComponent("sub", isDirectory: true)
        try FileManager.default.createDirectory(at: sub, withIntermediateDirectories: true)
        try FileManager.default.createSymbolicLink(
            at: dir.appendingPathComponent("link"), withDestinationURL: sub)
        let real = dir.appendingPathComponent("real", isDirectory: true)
        try plant(plaintextHead, asideName, in: real)
        let before = try listing(of: dir)
        #expect(before == ["link", "real"])
        let given = URL(fileURLWithPath: dir.path + "/link/../" + canonicalName)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.checkPreEncryptionOrphan(at: given)
        }
        guard case let .preEncryptionOrphan(recovery) = error else {
            Issue.record("expected preEncryptionOrphan, got \(String(describing: error))")
            return
        }
        #expect(recovery == dir.path + "/link/../" + asideName)
        #expect(try listing(of: dir) == before)
    }

    /// T18: the empty path passes. `URL(fileURLWithPath: "")` is its Swift form (the Rust form is
    /// `Path::new("")`). The guard must not refuse it, whatever path text Foundation gives the
    /// empty string.
    @Test("T18: the empty path passes")
    func t18EmptyPathPasses() throws {
        try Migrator.checkPreEncryptionOrphan(at: URL(fileURLWithPath: ""))
    }

    /// T19: a trailing `..` names no entry of its own, so the builder returns none and the check
    /// passes before any entry is probed. The aside for a canonical named `missing` is planted
    /// beside it. A check that dropped the trailing `..` and looked at `<dir>/missing` would refuse
    /// on that aside, so the planted file is what makes the pass a real discrimination.
    @Test("T19: a canonical that ends in .. passes")
    func t19TrailingDotDotPasses() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(plaintextHead, "missing.pre-encryption", in: dir)
        let before = try listing(of: dir)

        try Migrator.checkPreEncryptionOrphan(at: URL(fileURLWithPath: dir.path + "/missing/.."))
        #expect(try listing(of: dir) == before)
    }

    /// T22 (R-93 ruling 5, relative path): a relative canonical path is joined to the working
    /// directory before the component rules, so the refusal names the aside under that directory.
    /// The relative text climbs from the working directory to the root with one `..` per
    /// component, then descends into the temporary directory where the aside sits. The `..` stay
    /// in the recovery as written. No test changes directory, because the working directory is
    /// process-wide and the tests run in parallel. The URL comes from `URL(string:)`, since
    /// `URL(fileURLWithPath:)` would make the path absolute before the check saw it.
    @Test("T22: a relative canonical path refuses, naming the aside under the working directory")
    func t22RelativeCanonicalRefusesWithJoinedRecovery() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(plaintextHead, asideName, in: dir)
        let before = try listing(of: dir)

        let cwd = FileManager.default.currentDirectoryPath
        let climb = Array(repeating: "..", count: cwd.split(separator: "/").count)
        let rel = (climb + [String(dir.path.dropFirst()), canonicalName]).joined(separator: "/")
        let given = try #require(URL(string: rel))
        #expect(given.path == rel, "the relative URL keeps its text as its path")

        let error = #expect(throws: MigrationError.self) {
            try Migrator.checkPreEncryptionOrphan(at: given)
        }
        guard case let .preEncryptionOrphan(recovery) = error else {
            Issue.record("expected preEncryptionOrphan, got \(String(describing: error))")
            return
        }
        #expect(recovery == cwd + "/" + rel + ".pre-encryption")
        #expect(try listing(of: dir) == before)
    }

    /// B1 to B11 and B13 to B15: `preEncryptionAsidePath(for:)` builds the aside from the path's
    /// components. A relative path is joined to the working directory first. Empty and `.`
    /// components are dropped. `..` is kept as written, because the kernel resolves it when the
    /// probe follows the path. No aside is built when no entry name is left or the last name is `..`.
    @Test("B1 to B11 and B13 to B15: the guard-only aside builder", arguments: builderVectors)
    fileprivate func builderBuildsExpectedAside(_ vector: BuilderVector) {
        #expect(Migrator.preEncryptionAsidePath(for: vector.input) == vector.expected)
    }
}
