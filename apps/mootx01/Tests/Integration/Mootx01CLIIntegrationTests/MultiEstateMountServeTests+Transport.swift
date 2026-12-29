// MultiEstateMountServeTests+Transport.swift
//
// MultiEstateMountServeTests, refusal 2: a --mount serve needs HTTP. The stdio refusal, the
// environment port's parity with Rust, and an invalid --http value with --mount.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension MultiEstateMountServeTests {

    // Refusal 2: no HTTP. A stdio serve has no resident to mount beside.

    @Test("serve without --http refuses --mount with the resident-daemon line, exit 1")
    func stdioRefusesMount() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(["serve", "--mount", "ghost"], in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: --mount needs the resident daemon (--http / MOOTX01_HTTP_PORT); a stdio serve opens only the default estate.",
            in: scratch, catalogBefore: before)
    }

    @Test("the stdio refusal comes before a --db that does not resolve, as in the Rust port")
    func stdioRefusalBeforeDbError() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--db", "nosuch", "--mount", "ghost"], in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: --mount needs the resident daemon (--http / MOOTX01_HTTP_PORT); a stdio serve opens only the default estate.",
            in: scratch, catalogBefore: before)
    }

    @Test("--http 0 is an HTTP serve, as in the Rust port: the transport check passes, so the stdio refusal does not fire")
    func httpZeroIsATransport() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        // `x` is not registered, so the serve stops at the unregistered-name refusal. That
        // refusal comes after the transport check and before any port is hunted or bound.
        let run = try await MultiEstateMountCLI.run(["serve", "--http", "0", "--mount", "x"], in: scratch)

        #expect(!run.stderr.contains("--mount needs the resident daemon"),
                "port 0 is a --http value, so the stdio refusal must not fire")
        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: no estate named 'x' is registered. Run `mootx01 db list`.",
            in: scratch, catalogBefore: before)
    }

    @Test("an unregistered --mount is named before a --db that does not resolve, over HTTP")
    func unregisteredMountBeforeDbError() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--http", "4311", "--db", "nosuch", "--mount", "ghost"], in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: no estate named 'ghost' is registered. Run `mootx01 db list`.",
            in: scratch, catalogBefore: before)
    }

    @Test("an empty MOOTX01_HTTP_PORT counts as no HTTP and refuses --mount, exit 1")
    func emptyHTTPPortRefusesMount() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--mount", "ghost"], in: scratch,
            environment: [("MOOTX01_HTTP_PORT", "")])

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: --mount needs the resident daemon (--http / MOOTX01_HTTP_PORT); a stdio serve opens only the default estate.",
            in: scratch, catalogBefore: before)
    }

    @Test("MOOTX01_HTTP_PORT=abc counts as HTTP for --mount: the unregistered name is named, as in the Rust port")
    func invalidEnvironmentPortCountsAsHTTPForMount() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--mount", "x"], in: scratch,
            environment: [("MOOTX01_HTTP_PORT", "abc")])

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: no estate named 'x' is registered. Run `mootx01 db list`.",
            in: scratch, catalogBefore: before)
    }

    @Test("an invalid MOOTX01_HTTP_PORT with a valid --mount is refused after the mount checks, with the Rust port's line, exit 1")
    func invalidEnvironmentPortIsRefusedAfterMountChecks() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let arguments = ["serve", "--in-memory", "--mount", "alpha"]
        let parsed = try Mootx01.parseAsRoot(arguments)
        let serve = try #require(parsed as? ServeCommand)
        try #require(serve.inMemory)

        let alpha = try #require(try scratch.load().record(named: "alpha"))
        try #require(!FileManager.default.fileExists(atPath: alpha.databaseURL.path))

        let directory = try scratch.directoryPath(of: "alpha")
        let notice = "mootx01 serve: creating estate UNENCRYPTED — its manifest \(directory)/estate.json declares plaintext. Run `mootx01 upgrade` to encrypt."
        let run = try await MultiEstateMountCLI.run(
            arguments, in: scratch,
            environment: [("MOOTX01_HTTP_PORT", "abc")])

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: notice + "\nmootx01 fatal: MOOTX01_HTTP_PORT='abc' is not a valid TCP port (0–65535).",
            in: scratch, catalogBefore: before)
        #expect(!FileManager.default.fileExists(atPath: alpha.databaseURL.path),
                "a refused serve opens no mounted estate, so the alpha database is not created")
        #expect(!FileManager.default.fileExists(atPath: alpha.pidURL.path),
                "a refused serve writes no pid marker for the mounted estate")
    }

    @Test("an invalid --http value with or without --mount is a usage error", arguments: [false, true], [false, true])
    func invalidHTTPValueWithOrWithoutMountIsUsageError(_ frozen: Bool, _ withMount: Bool) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let args = ["serve"] + (frozen ? ["--frozen"] : []) + ["--http", "nope"]
            + (withMount ? ["--mount", "alpha"] : ["--in-memory"])
        let run = try await MultiEstateMountCLI.run(args, in: scratch)

        #expect(!run.timedOut, "the run did not finish: a usage error exits at once")
        #expect(run.exit == 64, "an invalid --http value is a usage error, exit 64")
        #expect(run.stdout == "", "a usage error prints nothing on stdout")
        #expect(run.stderr == "Error: '--http' expects a port number or 'auto', got 'nope'.\n",
                "stderr must be the line the Rust argument parser prints for the same argv")
        let after = try scratch.catalogBytes()
        #expect(after == before, "serve never writes the catalog")
        if withMount {
            let loaded = try scratch.load()
            let defaultRecord = try #require(loaded.records.first)
            #expect(!FileManager.default.fileExists(atPath: defaultRecord.databaseURL.path),
                    "a refused serve opens no estate, so the default database is not created")
            #expect(!FileManager.default.fileExists(atPath: defaultRecord.pidURL.path),
                    "a refused serve writes no pid marker")
            let alpha = try #require(loaded.record(named: "alpha"))
            #expect(!FileManager.default.fileExists(atPath: alpha.databaseURL.path))
            #expect(!FileManager.default.fileExists(atPath: alpha.pidURL.path))
        }
    }

    @Test("invalid MOOTX01_HTTP_PORT without --mount is refused", arguments: ["abc", "+80"])
    func serveInvalidHTTPPortEnvironmentIsRefusedWithExitOne(_ value: String) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()
        let run = try await MultiEstateMountCLI.run(
            ["serve", "--in-memory"], in: scratch,
            environment: [("MOOTX01_HTTP_PORT", value)])

        #expect(!run.timedOut)
        #expect(run.exit == 1)
        #expect(run.stdout == "")
        #expect(run.stderr.contains("mootx01 fatal: MOOTX01_HTTP_PORT='\(value)' is not a valid TCP port (0–65535).\n"))
        #expect(!run.stderr.contains("mootx01 serve starting"))
        #expect(try scratch.catalogBytes() == before)
    }
}

#endif
