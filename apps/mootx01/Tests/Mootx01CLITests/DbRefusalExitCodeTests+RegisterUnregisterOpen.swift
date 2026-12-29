// DbRefusalExitCodeTests+RegisterUnregisterOpen.swift
//
// The db refusals exit-code suite's register, unregister and open refusals
// (S5-S8), run through `Mootx01.parseAsRoot` and `run()`.

#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.DbRefusalExitCodeTests {
    // MARK: - register, unregister, open (S5-S8), through parseAsRoot and run()

    @Test("registering a directory with no estate.json exits 1 with one line, no usage text")
    func registerMissingManifestExitsOne() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        let directory = scratch.directory("estates/nomanifest")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")

        let thrown = await Self.thrownByRun(["db", "register", directory.path])

        let error = try #require(thrown, "a directory with no manifest must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the missing-manifest refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: no estate at \(directory.path): its estate.json is missing",
                "the missing-manifest refusal prints one line, with no usage text")
    }

    @Test("unregistering a name that is not registered exits 1 with one line, no usage text")
    func unregisterUnknownExitsOne() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before an unregister")

        let thrown = await Self.thrownByRun(["db", "unregister", "ghost"])

        let error = try #require(thrown, "an unregistered name must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the unknown-name refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: no estate named 'ghost' is registered. Run `mootx01 db list`.",
                "the unknown-name refusal prints one line, with no usage text")
    }

    @Test("opening a path where a registered name is required exits 1 with one line, no usage text")
    func openPathnameExitsOne() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before an open")
        let value = scratch.directory("estates/ghost").path

        let thrown = await Self.thrownByRun(["db", "open", value])

        let error = try #require(thrown, "a path given to db open must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the pathname refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: `db open` takes a registered name; register '\(value)' first with `mootx01 db register`, or attach it for one invocation with `--db \(value)`.",
                "the pathname refusal prints one line, with no usage text")
    }

    @Test("opening a name that is not registered exits 1 with one line, no usage text")
    func openUnknownExitsOne() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before an open")

        let thrown = await Self.thrownByRun(["db", "open", "ghost"])

        let error = try #require(thrown, "an unregistered name must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the unknown-name refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: no estate named 'ghost' is registered. Run `mootx01 db list`.",
                "the unknown-name refusal prints one line, with no usage text")
    }
}
#endif
