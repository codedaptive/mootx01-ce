// DbCreateOrderTests+CleanupKeepsKey.swift
//
// The db create key-order suite's minted cleanups that are refused or do not
// finish (a swapped symlink, a late entry, a removal failure, an uninspectable
// directory): each keeps the minted key.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import ArgumentParser
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01
import Mootx01TestSupport

extension DrainClosesEstateTests.DbCreateOrderTests {
    @Test("minted manifest failure refuses a swapped symlink without releasing key custody")
    func mintedCreateManifestFailureWithSymlinkRefusesCleanup() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let recorder = KeyRecorder(origin: .minted)
        let record = scratch.record(for: "gate")
        let target = scratch.root.appendingPathComponent("outside")
        let holder = scratch.root.appendingPathComponent("holder")
        try FileManager.default.createDirectory(at: target, withIntermediateDirectories: true)
        let outside = target.appendingPathComponent("outside-bytes")
        let bytes = Data("unchanged outside bytes".utf8)
        try bytes.write(to: outside)
        var removalCalls: [URL] = []
        var message = ""
        do {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, estate in
                    try bytes.write(to: estate.directory.appendingPathComponent("held-bytes"))
                    try FileManager.default.moveItem(at: estate.directory, to: holder)
                    try FileManager.default.createSymbolicLink(at: estate.directory, withDestinationURL: target)
                    throw CleanupFailure.manifestFailure
                },
                removeEntry: { entry in
                    removalCalls.append(entry)
                    try FileManager.default.removeItem(at: entry)
                })
            Issue.record("manifest failure must fail create")
        } catch { message = String(describing: error) }
        let attributes = try? FileManager.default.attributesOfItem(atPath: record.directory.path)
        #expect(attributes?[.type] as? FileAttributeType == .typeSymbolicLink)
        #expect(try Data(contentsOf: outside) == bytes)
        #expect(try FileManager.default.contentsOfDirectory(atPath: target.path) == ["outside-bytes"])
        #expect(try Data(contentsOf: holder.appendingPathComponent("held-bytes")) == bytes)
        #expect(try FileManager.default.contentsOfDirectory(atPath: holder.path) == ["held-bytes"])
        #expect(recorder.provisionCalls.count == 1)
        #expect(removalCalls.isEmpty, "refusal must precede the removal boundary")
        #expect(recorder.disposedURLs.isEmpty, "the minted key must remain in custody")
        #expect(scratch.catalog.record(named: "gate") == nil)
        #expect(try persisted().record(named: "gate") == nil)
        #expect(message.contains("manifestFailure"))
        #expect(message.contains("Cleanup did not finish:"))
        #expect(message.contains("'\(record.directory.path)' is a symbolic link, not an estate directory; nothing was removed and the link is left in place"))
        #expect(!message.contains("cannot delete"), "create uses the unframed directory refusal")
        #expect(!message.contains("Nothing was created"))
    }

    /// Twin of the Rust
    /// `commands::db::tests::create_cleanup_of_a_file_landing_after_the_listing_keeps_the_key`.
    @Test("a late entry during minted cleanup keeps the key and the new files")
    func createCleanupOfAFileLandingAfterTheListingKeepsTheKey() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let recorder = KeyRecorder(origin: .minted)
        let record = scratch.record(for: "gate")
        let marker = record.directory.appendingPathComponent("marker")
        let planted = ["b-late", "a-late"].map { record.directory.appendingPathComponent($0) }
        let bytes = Data("late encrypted bytes".utf8)
        var removalCalls: [URL] = []
        var thrown: Error?
        do {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, _ in
                    try Data("original bytes".utf8).write(to: marker)
                    throw CleanupFailure.manifestFailure
                },
                removeEntry: { entry in
                    removalCalls.append(entry)
                    for file in planted { try bytes.write(to: file) }
                    try FileManager.default.removeItem(at: entry)
                })
        } catch { thrown = error }

        #expect(removalCalls == [marker], "the files land while the last listed entry is being removed")
        #expect(recorder.provisionCalls.count == 1)
        #expect(recorder.disposedURLs.count == 0, "a late entry must keep the minted encryption key")
        #expect(FileManager.default.fileExists(atPath: record.directory.path))
        for file in planted { #expect(try Data(contentsOf: file) == bytes) }
        #expect(scratch.catalog.record(named: "gate") == nil)
        #expect(try persisted().record(named: "gate") == nil)
        let failure = try #require(thrown as? DbFailure)
        #expect(failure.reason == "could not prepare estate 'gate': \(CleanupFailure.manifestFailure). Cleanup did not finish: the estate's files are removed, but its key could not be removed: install key at \(record.databaseURL.path) was not removed: its directory still holds a-late. Nothing was changed. Remove the estate's files first, then remove the key.")
    }

    @Test("minted removal failure keeps the key and reports incomplete cleanup")
    func mintedCreateRemovalFailureKeepsKey() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let recorder = KeyRecorder(origin: .minted)
        let record = scratch.record(for: "gate")
        let marker = record.directory.appendingPathComponent("marker")
        let bytes = Data("estate data remains".utf8)
        var removalCalls: [URL] = []
        var message = ""
        do {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, _ in
                    try bytes.write(to: marker)
                    throw CleanupFailure.manifestFailure
                },
                removeEntry: { entry in
                    removalCalls.append(entry)
                    throw CleanupFailure.removalFailure
                })
            Issue.record("manifest failure must fail create")
        } catch { message = String(describing: error) }
        #expect(removalCalls == [marker])
        #expect(message.contains("could not remove '\(marker.path)': \(CleanupFailure.removalFailure)"))
        #expect(try Data(contentsOf: marker) == bytes)
        #expect(recorder.provisionCalls.count == 1)
        #expect(recorder.disposedURLs.isEmpty, "removal failure must keep the minted key")
        #expect(scratch.catalog.record(named: "gate") == nil)
        #expect(try persisted().record(named: "gate") == nil)
        #expect(message.contains("manifestFailure"))
        #expect(message.contains("removalFailure"))
        #expect(message.contains("Cleanup did not finish:"))
        #expect(!message.contains("Nothing was created"))
    }

    @Test("minted cleanup of an uninspectable directory reports could not inspect, and keeps the key and the directory",
          .enabled(if: geteuid() != 0, "POSIX mode 000 does not deny root's inspection"))
    func mintedCleanupOfAnUninspectableDirectoryReportsCouldNotInspect() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let recorder = KeyRecorder(origin: .minted)
        let record = scratch.record(for: "gate")
        let directoryPath = record.directory.standardizedFileURL.path
        let parent = record.directory.deletingLastPathComponent()
        // Restore the parent's mode on every exit path, so the scratch tree can be removed.
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: parent.path) }
        var inspected: Int32 = 0
        var inspectionError: Int32 = 0
        var thrown: Error?
        do {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, _ in
                    // lstat of the estate directory needs search permission on its parent.
                    try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: parent.path)
                    var status = stat()
                    inspected = lstat(directoryPath, &status)
                    inspectionError = errno
                    throw CleanupFailure.manifestFailure
                })
            Issue.record("manifest failure must fail create")
        } catch { thrown = error }
        try FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: parent.path)

        try #require(inspected != 0, "the unsearchable parent must make the estate directory uninspectable")
        #expect(inspectionError != ENOENT, "the fixture must be an inspection failure, not an absent directory")
        let failure = try #require(thrown as? DbFailure)
        let cause = String(cString: strerror(inspectionError))
        #expect(failure.reason == "could not prepare estate 'gate': \(CleanupFailure.manifestFailure). Cleanup did not finish: could not inspect '\(directoryPath)': \(cause); nothing was removed")
        #expect(recorder.provisionCalls.count == 1)
        #expect(recorder.disposedURLs.isEmpty, "a refused cleanup must never dispose the minted key")
        #expect(FileManager.default.fileExists(atPath: directoryPath), "the directory stays when cleanup is refused")
        #expect(scratch.catalog.record(named: "gate") == nil)
        #expect(try persisted().record(named: "gate") == nil)
    }
}
#endif
