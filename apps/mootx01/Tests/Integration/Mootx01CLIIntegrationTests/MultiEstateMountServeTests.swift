// MultiEstateMountServeTests.swift
//
// C4: `mootx01 serve --mount <name>`, MOOTX01_CLI_SPEC § 5.17. This file holds the suite and
// the frozen-posture refusals; the transport refusals, the catalog-name refusals, where a
// skip line falls, and the recorded-mount notice are in its `+` files.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

// MARK: - serve --mount refusals (C4)

@Suite("MultiEstateMount: serve refuses a --mount argument before anything opens, and reports a skipped mount first", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountServeTests {

    // Refusal 1: frozen posture. Checked first of the mount refusals, so it wins over the --in-memory,
    // no-HTTP and unregistered checks (a bad --http value is a usage error before it). The values used
    // below ("ghost") would fail those too.

    @Test("serve --frozen refuses --mount with the frozen line, exit 1", arguments: [false, true])
    func frozenFlagRefusesMount(_ inMemory: Bool) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let args = ["serve", "--frozen"] + (inMemory ? ["--in-memory"] : []) + ["--mount", "ghost"]
        let run = try await MultiEstateMountCLI.run(args, in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: --mount cannot be combined with --frozen / MOOTX01_FROZEN=1 — a frozen serve mounts only the default estate.",
            in: scratch, catalogBefore: before)
    }

    @Test("MOOTX01_FROZEN=1 refuses --mount with the same frozen line, exit 1")
    func frozenEnvironmentRefusesMount() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--mount", "ghost"], in: scratch,
            environment: [("MOOTX01_FROZEN", "1")])

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: --mount cannot be combined with --frozen / MOOTX01_FROZEN=1 — a frozen serve mounts only the default estate.",
            in: scratch, catalogBefore: before)
    }

    @Test("the frozen-mount refusal comes before the existing frozen-with-HTTP refusal")
    func frozenMountRefusalPrecedesFrozenHTTP() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--frozen", "--http", "19101", "--mount", "alpha"], in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: --mount cannot be combined with --frozen / MOOTX01_FROZEN=1 — a frozen serve mounts only the default estate.",
            in: scratch, catalogBefore: before)
    }

    /// MOOTX01_CLI_SPEC § 5.4: frozen with `--in-memory` is refused before anything opens, even when `--db` names no estate.
    @Test("serve --in-memory with the frozen posture is refused before anything opens, exit 1")
    func frozenInMemoryIsRefusedBeforeAnythingOpens() async throws {
        let line = "mootx01 serve fatal: --in-memory cannot be combined with --frozen / MOOTX01_FROZEN=1 — a frozen serve requires an existing estate."

        // Case 1: the --frozen flag.
        do {
            let scratch = try MultiEstateMountScratch()
            defer { scratch.tearDown() }
            let before = try scratch.catalogBytes()

            let run = try await MultiEstateMountCLI.run(["serve", "--frozen", "--in-memory"], in: scratch)

            try MultiEstateMountCLI.expectServeRefusal(run, line: line, in: scratch, catalogBefore: before)
        }

        // Case 2: the MOOTX01_FROZEN=1 environment value.
        do {
            let scratch = try MultiEstateMountScratch()
            defer { scratch.tearDown() }
            let before = try scratch.catalogBytes()

            let run = try await MultiEstateMountCLI.run(
                ["serve", "--in-memory"], in: scratch,
                environment: [("MOOTX01_FROZEN", "1")])

            try MultiEstateMountCLI.expectServeRefusal(run, line: line, in: scratch, catalogBefore: before)
        }

        // Case 3: a --db that names no registered estate. The frozen refusal still comes first.
        do {
            let scratch = try MultiEstateMountScratch()
            defer { scratch.tearDown() }
            let before = try scratch.catalogBytes()

            let run = try await MultiEstateMountCLI.run(
                ["serve", "--frozen", "--in-memory", "--db", "nosuch"], in: scratch)

            try MultiEstateMountCLI.expectServeRefusal(run, line: line, in: scratch, catalogBefore: before)
        }
    }
}

#endif
