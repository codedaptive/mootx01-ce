#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
@testable import mootx01

@Suite("ServeMounts.openAll: held estates", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct ServeMountsHeldDatabaseIntegrationTests {
    private enum Repetition {
        case directory, directorySymlink, fileSymlink, fileHardLink, earlierMount
        case earlierFileSymlink, earlierFileHardLink
    }

    @Test func aPreparedMountRepeatingTheServedDirectoryIsSkippedBeforeItsOpen() async throws {
        try await check(.directory)
    }

    @Test func aPreparedMountWhoseDirectorySymlinksToTheServedDirectoryIsSkippedBeforeItsOpen() async throws {
        try await check(.directorySymlink)
    }

    @Test func aPreparedMountWhoseFileSymlinksToTheServedFileIsSkippedBeforeItsOpen() async throws {
        try await check(.fileSymlink)
    }

    @Test func aPreparedMountWhoseFileHardLinksToTheServedFileIsSkippedBeforeItsOpen() async throws {
        try await check(.fileHardLink)
    }

    @Test func aPreparedMountRepeatingAnEarlierOpenedMountIsSkippedBeforeItsOpen() async throws {
        try await check(.earlierMount)
    }

    @Test func aPreparedMountWhoseFileSymlinksToAnEarlierOpenedMountIsSkippedBeforeItsOpen() async throws {
        try await check(.earlierFileSymlink)
    }

    @Test func aPreparedMountWhoseFileHardLinksToAnEarlierOpenedMountIsSkippedBeforeItsOpen() async throws {
        try await check(.earlierFileHardLink)
    }

    @Test func aMountWhoseOpenFailedIsNotHeldSoItsAliasReachesItsOwnOpen() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let stale = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("stale", isDirectory: true), name: "stale")
        try FormatStampFixture.restamp(stale, to: FormatStampFixture.olderVersion)
        let link = scratch.estates.appendingPathComponent("alias", isDirectory: true)
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: stale.directory)
        let alias = EstateRecord(name: "alias", directory: link, kind: .transient)
        let kit = GeniusLocusKit()
        let owner = FormatStampFixture.owner()
        let residency = FormatStampFixture.residency()
        let reads = MountHeaderReads()
        let log = PlatformLogRecorder()
        let prepared: [ServeMounts.Prepared] = [
            .init(record: stale, recorded: false, flagged: true, encryption: .plaintext, declaration: nil),
            .init(record: alias, recorded: false, flagged: true, encryption: .plaintext, declaration: nil),
        ]
        try await FormatStampFixture.withSubjectRiderOff {
            let servedPrepared = ServeMounts.Prepared(record: served, recorded: false, flagged: false, encryption: .plaintext, declaration: nil)
            let held = try await ServeMounts.open(servedPrepared, kit: kit, owner: owner,
                residency: residency, port: FormatStampFixture.port, now: testNow)
            let (opened, stderr) = try await MultiEstateMountCloseFailureTests.capturingStderr(in: scratch) {
                await ServeMounts.$databaseHeaderReadProbe.withValue({ reads.record($0) }) {
                    await ServeMounts.$platformLogSink.withValue({ log.record($0) }) {
                        await ServeMounts.openAll(prepared, kit: kit, owner: owner, residency: residency,
                            port: FormatStampFixture.port, served: served, servedEstateUUID: held.handle.estateUUID,
                            now: testNow, rawArguments: ["stale", "alias"])
                    }
                }
            }
            #expect(opened.isEmpty)
            #expect(reads.value.map(\.path) == [stale.databaseURL.path, alias.databaseURL.path])
            let firstLine = MountSkipServe.skipLine("stale", reason: FormatStampText.mountDescription(stale, chain: FormatStampText.upgradeRequired), recorded: false, flagged: true)
            let aliasLine = MountSkipServe.skipLine("alias", reason: FormatStampText.mountDescription(alias, chain: FormatStampText.upgradeRequired), recorded: false, flagged: true)
            let lines = stderr.components(separatedBy: "\n")
            #expect(lines.contains(firstLine))
            #expect(lines.contains(aliasLine))
            #expect(log.value.map(\.privateMessage) == [firstLine, aliasLine])
            try await kit.close(held.handle)
        }
    }

    private func duplicateRecord(
        _ repetition: Repetition, scratch: MultiEstateMountScratch, served: EstateRecord, first: EstateRecord?
    ) throws -> EstateRecord {
        let duplicateDirectory: URL
        switch repetition {
        case .directory:
            duplicateDirectory = served.directory
        case .directorySymlink, .earlierMount:
            duplicateDirectory = scratch.estates.appendingPathComponent("dup", isDirectory: true)
            let target = first?.directory ?? served.directory
            try FileManager.default.createSymbolicLink(at: duplicateDirectory, withDestinationURL: target)
        case .fileSymlink, .fileHardLink, .earlierFileSymlink, .earlierFileHardLink:
            duplicateDirectory = scratch.estates.appendingPathComponent("dup", isDirectory: true)
            try FileManager.default.createDirectory(at: duplicateDirectory, withIntermediateDirectories: true)
            let database = duplicateDirectory.appendingPathComponent("estate.sqlite")
            let target = first?.databaseURL ?? served.databaseURL
            switch repetition {
            case .fileSymlink, .earlierFileSymlink:
                try FileManager.default.createSymbolicLink(at: database, withDestinationURL: target)
            default:
                try FileManager.default.linkItem(at: target, to: database)
            }
        }
        return EstateRecord(name: "dup", directory: duplicateDirectory, kind: .transient)
    }

    private func expectation(_ repetition: Repetition, duplicate: EstateRecord) -> (Bool, String) {
        let recorded: Bool
        let reason: String
        switch repetition {
        case .directory:
            recorded = true
            reason = "the estate directory \(duplicate.directory.path) is already served; an estate is served once"
        case .directorySymlink, .earlierMount:
            recorded = false
            reason = "the estate directory \(duplicate.directory.path) is already served; an estate is served once"
        case .fileSymlink, .fileHardLink, .earlierFileSymlink, .earlierFileHardLink:
            recorded = false
            reason = "the estate file \(duplicate.databaseURL.path) is already served; an estate is served once"
        }
        return (recorded, MountSkipServe.skipLine("dup", reason: reason, recorded: recorded, flagged: true))
    }

    private func assertSkipped(
        openedNames: [String], reads: MountHeaderReads, log: PlatformLogRecorder, stderr: String,
        first: EstateRecord?, duplicate: EstateRecord, expected: String
    ) {
        #expect(openedNames == (first == nil ? [] : ["first"]))
        #expect(!reads.value.contains { $0.path == duplicate.databaseURL.path })
        if let first {
            #expect(reads.value.map(\.path).filter { $0 == first.databaseURL.path }.count == 1)
        }
        #expect(stderr.components(separatedBy: "\n").contains(expected))
        #expect(log.value.count == 1)
        #expect(log.value.first?.privateMessage == expected)
        #expect(log.value.first?.publicMessage.contains(duplicate.directory.path) == false)
    }

    private func check(_ repetition: Repetition) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let first: EstateRecord?
        switch repetition {
        case .earlierMount, .earlierFileSymlink, .earlierFileHardLink:
            first = try await FormatStampFixture.provisionCurrent(
                at: scratch.estates.appendingPathComponent("first", isDirectory: true), name: "first")
        default:
            first = nil
        }
        let duplicate = try duplicateRecord(repetition, scratch: scratch, served: served, first: first)
        let (recorded, expected) = expectation(repetition, duplicate: duplicate)
        let kit = GeniusLocusKit()
        let owner = FormatStampFixture.owner()
        let residency = FormatStampFixture.residency()
        let servedPrepared = ServeMounts.Prepared(record: served, recorded: false, flagged: false, encryption: .plaintext, declaration: nil)
        let duplicatePrepared = ServeMounts.Prepared(record: duplicate, recorded: recorded, flagged: true, encryption: .plaintext, declaration: nil)
        let prepared: [ServeMounts.Prepared]
        if let first {
            prepared = [.init(record: first, recorded: false, flagged: true, encryption: .plaintext, declaration: nil), duplicatePrepared]
        } else {
            prepared = [duplicatePrepared]
        }
        try await FormatStampFixture.withSubjectRiderOff {
            let held = try await ServeMounts.open(servedPrepared, kit: kit, owner: owner,
                residency: residency, port: FormatStampFixture.port, now: testNow)
            let reads = MountHeaderReads()
            let log = PlatformLogRecorder()
            let (opened, stderr) = try await MultiEstateMountCloseFailureTests.capturingStderr(in: scratch) {
                await ServeMounts.$registeredIdentityKeyStoreOverride.withValue(InMemoryEstateIdentityKeyStore()) {
                    await ServeMounts.$databaseHeaderReadProbe.withValue({ reads.record($0) }) {
                        await ServeMounts.$platformLogSink.withValue({ log.record($0) }) {
                            await ServeMounts.openAll(prepared, kit: kit, owner: owner, residency: residency,
                                port: FormatStampFixture.port, served: served,
                                servedEstateUUID: held.handle.estateUUID, now: testNow, rawArguments: ["dup"])
                        }
                    }
                }
            }
            assertSkipped(openedNames: opened.map { $0.handle.estateName }, reads: reads, log: log,
                stderr: stderr, first: first, duplicate: duplicate, expected: expected)
            for mount in opened { try await kit.close(mount.handle) }
            try await kit.close(held.handle)
        }
    }
}
#endif
