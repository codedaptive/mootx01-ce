// MultiEstateMountServeTests+SkipOrder.swift
//
// MultiEstateMountServeTests: where a skipped mount's line falls against the served estate's
// own refusals and the port hunt.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension MultiEstateMountServeTests {

    @Test("a skipped --mount is reported before the served estate's posture refusal, which still exits 1 with nothing opened")
    func mountSkipPrecedesServedPosture() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()
        let directory = try scratch.removeDirectory(of: "bare")

        // The served estate's posture cannot resolve: its manifest is not JSON, so reading it
        // throws. Rust resolves the served posture after the mount checks (serve.rs, the served
        // posture follows the mount checks), so the skip line prints first and the served
        // estate's refusal ends the serve.
        let defaultRecord = try #require(try scratch.load().records.first)
        try FileManager.default.createDirectory(
            at: defaultRecord.manifestURL.deletingLastPathComponent(),
            withIntermediateDirectories: true)
        try Data("not json".utf8).write(to: defaultRecord.manifestURL)
        let postureError = try FormatStampFixture.thrownError {
            _ = try ServeCommand.resolveAtRestPosture(for: defaultRecord)
        }

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--http", "auto", "--mount", "bare"], in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: MountSkipServe.skipLine("bare", reason: "no estate at \(directory)", recorded: false, flagged: true)
                + "\nmootx01 serve fatal: estate encryption posture unavailable: \(postureError)",
            in: scratch, catalogBefore: before)
    }

    // A recorded mount's skip line names `db unmount`, the command that takes it off the
    // mounted list. A recorded mount that a `--mount` argument also names needs both: the line
    // names `db unmount` and the `--mount` argument to remove. The served estate's posture
    // refusal ends each serve after the plan, so nothing opens and no Keychain is reached.
    @Test("a skipped recorded mount ends with the db unmount hint, and also names the --mount argument to remove when --mount names it too",
          arguments: [[String](), ["--mount", "bare"]])
    func recordedMountSkipNamesUnmount(flagged: [String]) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("bare")
        let before = try scratch.catalogBytes()
        let directory = try scratch.removeDirectory(of: "bare")

        let defaultRecord = try #require(try scratch.load().records.first)
        try FileManager.default.createDirectory(
            at: defaultRecord.manifestURL.deletingLastPathComponent(),
            withIntermediateDirectories: true)
        try Data("not json".utf8).write(to: defaultRecord.manifestURL)
        let postureError = try FormatStampFixture.thrownError {
            _ = try ServeCommand.resolveAtRestPosture(for: defaultRecord)
        }

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--http", "auto"] + flagged, in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: MountSkipServe.skipLine("bare", reason: "no estate at \(directory)", recorded: true,
                                          flagged: !flagged.isEmpty)
                + "\nmootx01 serve fatal: estate encryption posture unavailable: \(postureError)",
            in: scratch, catalogBefore: before)
    }

    @Test("a served posture that cannot resolve is named alone: no startup line and no mounted-estate notice come before it")
    func servedPostureRefusalPrecedesStartupLine() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        // The served estate's manifest is not JSON, so its posture cannot resolve. `alpha` is a
        // valid mount whose manifest declares plaintext, so its encryption-pending notice prints when its
        // posture resolves. The served posture resolves before the mounts' postures and before
        // the startup line, so neither prints. No socket is bound before the refusal, so the
        // explicit port is never probed.
        let defaultRecord = try #require(try scratch.load().records.first)
        try FileManager.default.createDirectory(
            at: defaultRecord.manifestURL.deletingLastPathComponent(),
            withIntermediateDirectories: true)
        try Data("not json".utf8).write(to: defaultRecord.manifestURL)

        // `resolveServedPosture` logs "estate encryption posture unavailable: \(error)" with the
        // error `resolveAtRestPosture` throws, so the expected line is built from that same error.
        var postureError: (any Error)?
        do {
            _ = try ServeCommand.resolveAtRestPosture(for: defaultRecord)
        } catch {
            postureError = error
        }
        let error = try #require(postureError, "the served estate's posture must not resolve")
        let line = "mootx01 serve fatal: estate encryption posture unavailable: \(error)"

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--http", "19106", "--mount", "alpha"], in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run, line: line, in: scratch, catalogBefore: before)
        #expect(!run.stderr.contains("serve starting"),
                "the startup line must not print before the served posture refusal")
        #expect(!run.stderr.contains("UNENCRYPTED"),
                "the mounted estate's notice must not print before the served posture refusal")
    }

    // slow: one estate is provisioned, then one resident serve starts and stops when the
    // transport seam returns.
    @Test("a skipped --mount is reported before the port hunt: with --http auto and a busy start port, the skip line precedes the hunt line, and the serve carries on")
    func mountSkipPrecedesPortHunt() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()
        let directory = try scratch.removeDirectory(of: "bare")
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")

        // `--http auto` hunts from `MootPaths.defaultResidentPort` upward, and prints
        // "port N busy; hunted to M" only when a hunt runs and its start port is busy. An
        // explicit `--http <port>` is never probed, so only `auto` can show the order. Hold the
        // start port on loopback. If another process already holds it, the bind below fails
        // and the start port is busy all the same. The hunt's own probes bind and release;
        // the transport seam returns before the hunted port is bound for serving.
        let start = UInt16(MootPaths.defaultResidentPort)
        let held = Darwin.socket(AF_INET, SOCK_STREAM, 0)
        try #require(held >= 0, "socket() failed")
        defer { Darwin.close(held) }
        var address = sockaddr_in()
        address.sin_family = sa_family_t(AF_INET)
        address.sin_port = start.bigEndian
        address.sin_addr = in_addr(s_addr: inet_addr("127.0.0.1"))
        let bound = withUnsafePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                Darwin.bind(held, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) == 0
            }
        }
        if bound {
            try #require(Darwin.listen(held, 1) == 0, "listen failed")
        }

        let skip = MountSkipServe.skipLine("bare", reason: "no estate at \(directory)", recorded: false, flagged: true)
        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--http", "auto", "--db", served.directory.path, "--mount", "bare"], in: scratch)

        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: skip, paths: try MountSkipServe.paths(of: "bare", in: scratch), served: ["served"])
        let lines = run.stderr.components(separatedBy: "\n")
        let skipAt = lines.firstIndex(of: skip)
        let huntAt = lines.firstIndex { $0.hasPrefix("mootx01 serve: port ") && $0.contains(" busy; hunted to ") }
        #expect(huntAt != nil, "the start port is busy, so the hunt line prints; stderr was: \(run.stderr)")
        if let skipAt, let huntAt {
            #expect(skipAt < huntAt, "the skip line comes before the port hunt")
        }
        #expect(try scratch.catalogBytes() == before, "serve never writes the catalog")
    }
}

#endif
