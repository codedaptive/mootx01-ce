// DbDeleteAuthenticationTests+DirectoryGuard.swift
//
// The db delete authentication suite's directory guard: a missing, unreadable,
// dangling-link, symlinked or regular-file estate directory is refused before
// anything is removed.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import ArgumentParser
import AriaMCP
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

extension DrainClosesEstateTests.DbDeleteAuthenticationTests {
    /// A registered estate whose directory is missing (`lstat` ENOENT, as on an
    /// unmounted volume or under a renamed parent) is refused before anything is
    /// removed, like any other inspection failure. The delete authenticates, then
    /// refuses with `DbRefusal`: no key is disposed of and the catalog
    /// record stays, and the estate's files, which were never touched, are not
    /// claimed as deleted. Only an owner who makes an empty directory at that path
    /// and reruns the delete finishes the removal, deliberately.
    /// Twin of the Rust
    /// `commands::db::tests::delete_of_a_missing_estate_directory_refuses_and_keeps_the_key_and_record`.
    @Test("a delete of an estate whose directory is missing refuses before removing anything, and keeps the key and the record")
    func deleteOfAMissingEstateDirectoryRefusesAndKeepsTheKeyAndRecord() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.allow)
        let directory = scratch.victim.directory
        try FileManager.default.removeItem(at: directory)
        var status = stat()
        let inspected = lstat(directory.standardizedFileURL.path, &status)
        let inspectionError = errno
        try #require(inspected != 0)
        try #require(inspectionError == ENOENT, "the fixture must be genuinely absent")
        var disposed = false

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        var thrown: Error?
        do {
            try await DbDeleteCommand.performDelete(name: "victim", yes: true, authority: authority,
                                                    confirm: { _ in false },
                                                    disposeKey: { _ in disposed = true; return [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in },
                                                    catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        let expected = DbRefusal("cannot delete estate 'victim': could not inspect '\(directory.standardizedFileURL.path)': \(String(cString: strerror(inspectionError))); nothing was removed")
        let refusal = thrown as? DbRefusal
        #expect(refusal == expected, "a missing directory must be refused with the inspection text, not treated as already removed")
        #expect(authority.requestedTiers == [.secret])
        #expect(!disposed, "a missing directory must never authorize key disposal")
        #expect(scratch.catalog.record(named: "victim") != nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") != nil)
    }

    /// Twin of the Rust `commands::db::tests::unreadable_estate_directory_refuses`.
    @Test("an unreadable parent is an inspection failure, not an already-removed estate",
          .enabled(if: geteuid() != 0, "POSIX mode 000 does not deny root's inspection"))
    func unreadableEstateDirectoryRefuses() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.allow)
        let directory = scratch.victim.directory
        let parent = directory.deletingLastPathComponent()
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: parent.path)
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: parent.path) }

        var status = stat()
        let inspected = lstat(directory.path, &status)
        let inspectionError = errno
        try #require(inspected != 0)
        try #require(inspectionError == EACCES, "the fixture must produce permission denied, not not-found")
        try #require(scratch.catalogIsScratch)
        var disposed = false
        var thrown: Error?
        do {
            try await DbDeleteCommand.performDelete(name: "victim", yes: true, authority: authority,
                                                    confirm: { _ in false },
                                                    disposeKey: { _ in disposed = true; return [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in },
                                                    catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        #expect(thrown is DbRefusal, "the directory guard must refuse the inspection failure")
        let message = thrown.map { String(describing: $0) } ?? "no error was thrown"
        #expect(message == "cannot delete estate 'victim': could not inspect '\(directory.path)': \(String(cString: strerror(inspectionError))); nothing was removed")
        #expect(authority.requestedTiers == [.secret])
        #expect(!disposed, "an inspection failure must never authorize key disposal")
        #expect(scratch.catalog.record(named: "victim") != nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") != nil)
        try FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: parent.path)
        #expect(try String(contentsOf: scratch.victim.databaseURL, encoding: .utf8) == "estate-bytes")
    }

    /// Twin of the Rust `commands::db::tests::dangling_estate_directory_refuses`.
    @Test("a dangling estate-directory link is refused, not treated as already removed")
    func danglingEstateDirectoryRefuses() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.allow)
        let directory = scratch.victim.directory
        let missingTarget = scratch.root.appendingPathComponent("missing-target", isDirectory: true)
        try FileManager.default.removeItem(at: directory)
        try FileManager.default.createSymbolicLink(at: directory, withDestinationURL: missingTarget)

        try #require(scratch.catalogIsScratch)
        var disposed = false
        var thrown: Error?
        do {
            try await DbDeleteCommand.performDelete(name: "victim", yes: true, authority: authority,
                                                    confirm: { _ in false },
                                                    disposeKey: { _ in disposed = true; return [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in },
                                                    catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        let message = thrown.map { String(describing: $0) } ?? "no error was thrown"
        #expect(message == "cannot delete estate 'victim': '\(directory.path)' is a symbolic link, not an estate directory; nothing was removed and the link is left in place")
        #expect(authority.requestedTiers == [.secret])
        #expect(!disposed)
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: directory.path) == missingTarget.path)
        #expect(scratch.catalog.record(named: "victim") != nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") != nil)
    }

    /// Twin of the Rust `commands::db::tests::symlinked_estate_directory_refuses`.
    /// The other Rust counterpart is
    /// `commands::db::tests::remove_refuses_a_symlinked_estate_directory_spelled_with_a_trailing_separator`,
    /// which passes `<dir>/` to the remove helper directly.
    /// This test registers the estate as `<dir>/`. `register` appends a record
    /// that stores `directory.standardizedFileURL` (`EstateRecord.init`), and the
    /// delete guard lstats `directory.standardizedFileURL.path` (`refuseUnlessEstateDirectory`),
    /// which has no trailing separator.
    /// So the guard sees `<dir>` and refuses the link itself. This test proves that
    /// normalization and that refusal. It does not hand the private guard a raw
    /// `<dir>/`. The Rust remove-helper twin does: it passes `<dir>/` to
    /// `remove_estate_files_then_key`, which rebuilds the path from its components
    /// before its guard and listing, and asserts `refuse_unless_estate_directory`
    /// directly on the raw spelling, which drops the separator itself. The Rust delete twin also
    /// checks that the `db.key` file behind the link stays; this port keeps an
    /// estate's key in the Keychain, not in the estate directory, so there is no
    /// key file here to check. Swift delete and minted-key create cleanup share
    /// `refuseUnlessEstateDirectory`: both refuse the link before removal, and
    /// create keeps its minted key on refusal. Non-minted create cleanup removes
    /// the directory without disposing any key, as in Rust's `remove_dir_all`
    /// branch.
    @Test("an estate directory that is a symbolic link refuses before anything is removed, and keeps the link, its target's files and the catalog record")
    func symlinkedEstateDirectoryRefuses() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.allow)
        let link = scratch.victim.directory
        // Move the estate's files aside and put a link where the estate directory
        // was, pointing at a folder that holds the estate files plus one more
        // file. A delete that followed the link would remove that folder's contents.
        let holder = link.deletingLastPathComponent().appendingPathComponent("holder", isDirectory: true)
        try FileManager.default.moveItem(at: link, to: holder)
        let keep = holder.appendingPathComponent("keep.txt")
        try Data("keep".utf8).write(to: keep)
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: holder)

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        // Register the estate again, its directory spelled with a trailing separator.
        try scratch.catalog.remove(name: "victim")
        try scratch.catalog.register(name: "victim", directory: URL(fileURLWithPath: link.path + "/"))
        var thrown: Error?
        do {
            try await DbDeleteCommand.performDelete(name: "victim", yes: true, authority: authority,
                                                    confirm: { _ in false }, disposeKey: { _ in [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in }, catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        let message = thrown.map { String(describing: $0) } ?? "no error was thrown"
        #expect(authority.requestedTiers == [.secret], "authentication runs before the refusal")
        #expect(message == "cannot delete estate 'victim': '\(link.path)' is a symbolic link, not an estate directory; nothing was removed and the link is left in place")
        let linkType = try FileManager.default.attributesOfItem(atPath: link.path)[.type] as? FileAttributeType
        #expect(linkType == .typeSymbolicLink, "the link is left in place")
        #expect(FileManager.default.fileExists(atPath: keep.path), "the link's target keeps its files")
        #expect(scratch.catalog.record(named: "victim")?.directory.path == link.path,
                "the record stays and names the directory without the trailing separator")
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim")?.directory.path == link.path)
    }

    /// Twin of the Rust `commands::db::tests::regular_file_estate_directory_refuses`.
    /// A regular file where the estate directory should be is refused before anything
    /// is removed, and the file and the catalog record are kept. This test makes no
    /// separator claim.
    @Test("an estate directory that is a regular file refuses before anything is removed, and keeps the file and the catalog record")
    func regularFileEstateDirectoryRefuses() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.allow)
        let directory = scratch.victim.directory
        try FileManager.default.removeItem(at: directory)
        try Data("not a directory".utf8).write(to: URL(fileURLWithPath: directory.path, isDirectory: false))

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        var thrown: Error?
        do {
            try await DbDeleteCommand.performDelete(name: "victim", yes: true, authority: authority,
                                                    confirm: { _ in false }, disposeKey: { _ in [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in }, catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        let message = thrown.map { String(describing: $0) } ?? "no error was thrown"
        #expect(message == "cannot delete estate 'victim': '\(directory.path)' is not a directory; nothing was removed")
        let fileType = try FileManager.default.attributesOfItem(atPath: directory.path)[.type] as? FileAttributeType
        #expect(fileType == .typeRegular, "the file is left in place")
        #expect(scratch.catalog.record(named: "victim") != nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") != nil)
    }
}
#endif
