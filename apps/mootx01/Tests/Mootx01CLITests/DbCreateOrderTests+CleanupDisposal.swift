// DbCreateOrderTests+CleanupDisposal.swift
//
// The db create key-order suite's cleanup disposal: completed cleanup disposes the
// minted key after the files, a disposal failure reports incomplete cleanup, and
// non-minted cleanup never disposes.

#if os(macOS)
import ArgumentParser
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01
import Mootx01TestSupport

extension DrainClosesEstateTests.DbCreateOrderTests {
    @Test("completed cleanup removes the files before disposing the minted key, and the emptied directory last")
    func successfulCleanupRemovesFilesBeforeDisposingKey() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let recorder = KeyRecorder()
        let record = scratch.record(for: "gate")
        var message = ""
        do {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide,
                disposeKey: { url in
                    #expect(isEmptyDirectory(record.directory), "the planted file must be removed, and the emptied directory must still exist, when disposal begins")
                    return recorder.dispose(url)
                }, catalog: &scratch.catalog,
                writeManifest: { _, estate in
                    // A planted file gives the cleanup entries to remove before the key goes.
                    try Data("planted".utf8).write(to: estate.directory.appendingPathComponent("planted"))
                    throw CleanupFailure.manifestFailure
                })
            Issue.record("manifest failure must fail create")
        } catch { message = String(describing: error) }
        #expect(recorder.disposedURLs == [record.databaseURL])
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
        #expect(message.contains("Nothing was created"))
        #expect(!message.contains("Cleanup did not finish:"))
    }

    @Test("disposal failure reports incomplete cleanup")
    func disposalFailureReportsIncompleteCleanup() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let recorder = KeyRecorder()
        let record = scratch.record(for: "gate")
        var disposalCalls = 0
        var message = ""
        do {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide,
                disposeKey: { _ in
                    disposalCalls += 1
                    return [CleanupFailure.disposalFailure]
                }, catalog: &scratch.catalog,
                writeManifest: { _, _ in throw CleanupFailure.manifestFailure })
            Issue.record("manifest failure must fail create")
        } catch { message = String(describing: error) }
        #expect(disposalCalls == 1)
        #expect(isEmptyDirectory(record.directory), "disposal failure must leave the emptied directory in place")
        #expect(message.contains("manifestFailure"))
        #expect(message.contains("disposalFailure"))
        #expect(message.contains("Cleanup did not finish:"))
        #expect(!message.contains("Nothing was created"))
    }

    @Test("non-minted removal failures report incomplete cleanup without disposing keys",
          arguments: ["existing", "recreatedFromBackup", "restoredFromBackup", "plaintext"])
    func nonMintedRemovalFailureReportsIncompleteCleanup(posture: String) throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let origin: EstateOpenPosture.KeyOrigin = switch posture {
        case "existing": .existing
        case "recreatedFromBackup": .recreatedFromBackup
        default: .restoredFromBackup
        }
        let recorder = KeyRecorder(origin: origin)
        let record = scratch.record(for: "gate")
        var removalCalls = 0
        var message = ""
        do {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: posture == "plaintext", now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, _ in throw CleanupFailure.manifestFailure },
                removeDirectory: { _ in
                    removalCalls += 1
                    throw CleanupFailure.removalFailure
                })
            Issue.record("manifest failure must fail create")
        } catch { message = String(describing: error) }
        #expect(removalCalls == 1)
        #expect(FileManager.default.fileExists(atPath: record.directory.path))
        #expect(recorder.provisionCalls.count == (posture == "plaintext" ? 0 : 1))
        #expect(recorder.disposedURLs.isEmpty)
        #expect(scratch.catalog.record(named: "gate") == nil)
        #expect(try persisted().record(named: "gate") == nil)
        #expect(message.contains("manifestFailure"))
        #expect(message.contains("removalFailure"))
        #expect(message.contains("Cleanup did not finish:"))
        #expect(!message.contains("Nothing was created"))
    }
}
#endif
