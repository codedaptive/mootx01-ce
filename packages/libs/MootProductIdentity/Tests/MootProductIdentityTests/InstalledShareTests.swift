// InstalledShareTests.swift — the installed-share resolver's own rules.

import Foundation
import Testing
@testable import MootProductIdentity

@Suite("installed share")
struct InstalledShareTests {
    /// A path that does not exist has its `.` and `..` folded lexically.
    @Test("a missing executable is folded lexically")
    func aMissingExecutableIsFoldedLexically() {
        let missing = URL(fileURLWithPath: "/installed-share-missing/a/bin/../bin/mootx01")
        #expect(MootProductIdentity.InstalledShare.shareDirectory(executableURL: missing).path
            == "/installed-share-missing/a/share/mootx01")
    }

    /// R-215: a missing relative input is taken against the working directory, so `bin/../<unique>/mootx01` answers `<cwd>/<unique>`.
    @Test func aMissingRelativeInputFoldsAgainstTheWorkingDirectory() {
        let cwd = FileManager.default.currentDirectoryPath
        let unique = "mpi-r215-\(UUID().uuidString)"
        #expect(!FileManager.default.fileExists(atPath: cwd + "/" + unique))
        let input = URL(fileURLWithPath: "bin/../\(unique)/mootx01")
        #expect(input.baseURL != nil)
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: input).path
            == cwd + "/" + unique)
    }

    /// R-215: a missing relative input may leave the working directory, so `../<unique>/mootx01` answers the parent of `<cwd>`.
    @Test func aMissingRelativeInputCanLeaveTheWorkingDirectory() {
        let cwd = FileManager.default.currentDirectoryPath
        let unique = "mpi-r215-\(UUID().uuidString)"
        let expected = (cwd as NSString).deletingLastPathComponent + "/" + unique
        #expect(!FileManager.default.fileExists(atPath: expected))
        let input = URL(fileURLWithPath: "../\(unique)/mootx01")
        #expect(input.baseURL != nil)
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: input).path
            == expected)
    }

    /// R-215: an absolute missing input above the root folds to the root, so `/../<unique>/mootx01` answers `/<unique>`.
    @Test func aMissingInputAboveTheRootFoldsToTheRoot() {
        let unique = "mpi-r215-\(UUID().uuidString)"
        let input = URL(fileURLWithPath: "/../\(unique)/mootx01")
        #expect(input.baseURL == nil)
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: input).path == "/" + unique)
    }

    /// R-215 item 1, Swift only (a baseless non-file URL, which Rust's `&Path` cannot express: R-235 item 4, first bullet): a missing relative input joins the working directory read at the call before its `..` folds.
    @Test func aMissingRelativeInputInAURLWithNoBaseFoldsAgainstTheWorkingDirectory() {
        let cwd = FileManager.default.currentDirectoryPath
        let unique = "mpi-r215-\(UUID().uuidString)"
        #expect(!FileManager.default.fileExists(atPath: cwd + "/" + unique))
        let input = URL(string: "bin/../\(unique)/mootx01")!
        #expect(input.baseURL == nil)
        #expect(!input.isFileURL)
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: input).path
            == cwd + "/" + unique)
    }

    /// R-215 item 3, Swift only (a URL base, which Rust's `&Path` lacks: R-235 item 4, first bullet): a missing absolute path in a URL with a base answers its own directory.
    @Test func aMissingAbsoluteInputInAURLWithABaseAnswersItsOwnDirectory() throws {
        let unique = "mpi-r215-\(UUID().uuidString)"
        #expect(!FileManager.default.fileExists(atPath: "/" + unique))
        let input = try #require(URL(string: "/\(unique)/opt/pk/bin/mootx01",
                                     relativeTo: URL(fileURLWithPath: "/perkins-base/", isDirectory: true)))
        #expect(input.baseURL != nil)
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: input).path
            == "/\(unique)/opt/pk/bin")
    }

    /// R-215 item 1, Swift only (a URL base, which Rust's `&Path` lacks: R-235 item 4, first bullet): a relative input against a base that is not a directory URL joins the base's directory, as Foundation resolves it.
    @Test func aRelativeInputAgainstANonDirectoryBaseJoinsTheBaseDirectory() throws {
        let unique = "mpi-r215-\(UUID().uuidString)"
        #expect(!FileManager.default.fileExists(atPath: "/" + unique))
        let input = try #require(URL(string: "bin/mootx01",
                                     relativeTo: URL(fileURLWithPath: "/\(unique)/b", isDirectory: false)))
        #expect(input.path == "/\(unique)/bin/mootx01")
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: input).path
            == "/\(unique)/bin")
    }

    /// R-215 item 1, Swift only (a URL base, which Rust's `&Path` lacks: R-235 item 4, first bullet): an empty reference in a URL with a base names the base itself, as Foundation resolves it.
    @Test func anEmptyReferenceInAURLWithABaseNamesTheBaseItself() throws {
        let unique = "mpi-r215-\(UUID().uuidString)"
        #expect(!FileManager.default.fileExists(atPath: "/" + unique))
        let input = try #require(URL(string: "?q",
                                     relativeTo: URL(fileURLWithPath: "/\(unique)/bin/mootx01", isDirectory: false)))
        #expect(input.relativePath.isEmpty)
        #expect(input.path == "/\(unique)/bin/mootx01")
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: input).path
            == "/\(unique)/bin")
    }
}
