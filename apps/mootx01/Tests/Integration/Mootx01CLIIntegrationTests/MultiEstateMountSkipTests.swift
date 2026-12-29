// MultiEstateMountSkipTests.swift
//
// A mount that cannot be served is skipped and reported, and the serve carries on with the
// default estate and every mount that did open (R-301, MOOTX01_CLI_SPEC § 5.17). Swift port.
//
// Each case starts a real resident serve in this process through `MountSkipServe.run`
// (MountSkipServe.swift).

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import Mootx01TestSupport
@testable import mootx01

// MARK: - Skipped mounts

@Suite("MultiEstateMount: a mount that cannot be served is skipped and reported, and the serve carries on", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountSkipTests {

    // slow: two estates are provisioned and copied, then one resident serve starts.
    @Test("a mount whose estate is the default estate (one UUID) is skipped with the serve-once text, its manifest is left alone and its connection closed")
    func mountOfTheDefaultEstateIsSkipped() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let duplicate = try scratch.addEstate("dup", manifest: true)
        try MountSkipServe.copyDatabase(from: served, to: duplicate)
        let uuid = try MountSkipServe.estateUUID(of: served)
        let duplicateBefore = try FormatStampSnapshot(duplicate)
        let line = MountSkipServe.skipLine(
            "dup", reason: "estate \(uuid.uuidString.lowercased()) is already served; an estate is served once",
            recorded: false, flagged: true)

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--http", "\(MountSkipServe.port)", "--db", served.directory.path, "--mount", "dup"],
            in: scratch)

        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: ServeMounts.privatePaths(of: duplicate), served: ["served"])
        try MountSkipServe.expectManifestAndWALUntouched(duplicate, before: duplicateBefore)
    }

    // slow: three estates are provisioned or copied, then one resident serve starts.
    @Test("a second mount of one estate (one UUID under two names) is skipped with the serve-once text, its manifest is left alone and its connection closed")
    func secondMountOfOneEstateIsSkipped() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let firstRecord = try scratch.addEstate("first", manifest: true)
        let first = try await FormatStampFixture.provisionCurrent(at: firstRecord.directory, name: "first")
        let second = try scratch.addEstate("second", manifest: true)
        try MountSkipServe.copyDatabase(from: first, to: second)
        let uuid = try MountSkipServe.estateUUID(of: first)
        let secondBefore = try FormatStampSnapshot(second)
        let line = MountSkipServe.skipLine(
            "second", reason: "estate \(uuid.uuidString.lowercased()) is already served; an estate is served once",
            recorded: false, flagged: true)

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--http", "\(MountSkipServe.port)", "--db", served.directory.path,
             "--mount", "first", "--mount", "second"],
            in: scratch)

        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: ServeMounts.privatePaths(of: second), served: ["served", "first"])
        try MountSkipServe.expectManifestAndWALUntouched(second, before: secondBefore)
    }

    @Test("a mount whose directory is missing is skipped and reported, and the serve carries on")
    func mountWithMissingDirectoryIsSkipped() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let directory = try scratch.removeDirectory(of: "bare")
        let before = try scratch.catalogBytes()
        let line = MountSkipServe.skipLine("bare", reason: "no estate at \(directory)", recorded: false, flagged: true)

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--http", "\(MountSkipServe.port)", "--db", served.directory.path, "--mount", "bare"],
            in: scratch)

        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: try MountSkipServe.paths(of: "bare", in: scratch), served: ["served"])
        #expect(run.platformLog.map(\.publicMessage) == [
            "mootx01 serve: mount 'bare' skipped: no estate at [private-path]; remove `--mount bare` from the command.",
        ], "the directory is not in the public text: \(run.platformLog)")
        #expect(try scratch.catalogBytes() == before, "serve never writes the catalog")
        #expect(!FileManager.default.fileExists(atPath: directory))
    }

    // slow: one estate is provisioned, then one resident serve starts.
    @Test("a mount whose at-rest posture does not resolve is skipped and reported, and the serve carries on")
    func mountWhosePostureFailsIsSkipped() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let broken = try scratch.addEstate("broken", manifest: false)
        try Data("not json".utf8).write(to: broken.manifestURL)
        let postureError = try FormatStampFixture.thrownError {
            _ = try ServeCommand.resolveAtRestPosture(for: broken)
        }
        let namesBefore = try FormatStampFixture.names(in: broken.directory)
        let line = MountSkipServe.skipLine(
            "broken", reason: "estate encryption posture unavailable: \(postureError)", recorded: false, flagged: true)

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--http", "\(MountSkipServe.port)", "--db", served.directory.path, "--mount", "broken"],
            in: scratch)

        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: ServeMounts.privatePaths(of: broken), served: ["served"])
        #expect(try FormatStampFixture.names(in: broken.directory) == namesBefore,
                "nothing is written for a skipped mount")
    }

    // slow: one estate is provisioned, then one resident serve starts.
    @Test("a skipped mount whose directory has spaces leaves no fragment of it, and no /, in the public platform-log text; stderr keeps the path")
    func spacedDirectoryLeavesNoFragmentInThePublicText() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let directory = scratch.root.appendingPathComponent("Client Acme Merger/lab", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        var catalog = try scratch.load()
        try catalog.register(name: "lab", directory: directory)
        let shown = try scratch.removeDirectory(of: "lab")
        let paths = try MountSkipServe.paths(of: "lab", in: scratch)
        let line = MountSkipServe.skipLine("lab", reason: "no estate at \(shown)", recorded: false, flagged: true)

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--http", "\(MountSkipServe.port)", "--db", served.directory.path, "--mount", "lab"],
            in: scratch)

        MountSkipServe.expectCarriedOn(run, roster: roster, skip: line, paths: paths, served: ["served"])
        let publicText = run.platformLog.map(\.publicMessage)
        #expect(publicText == [
            "mootx01 serve: mount 'lab' skipped: no estate at [private-path]; remove `--mount lab` from the command.",
        ], "the directory is replaced whole: \(publicText)")
        for fragment in ["Client", "Acme", "Merger", scratch.root.lastPathComponent] {
            #expect(!publicText.contains { $0.contains(fragment) },
                    "no fragment of the directory (\(fragment)) is in the public text: \(publicText)")
        }
    }
}
#endif
