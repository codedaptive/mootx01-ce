// MultiEstateMountServeTests+CatalogNames.swift
//
// MultiEstateMountServeTests, refusal 3: each --mount value resolved against the install
// catalog, in argv order.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension MultiEstateMountServeTests {

    // Refusal 3: each value resolved against the install catalog, in argv order.

    @Test("a --mount value that is a <dir>/<name> selector is refused, exit 1")
    func mountSelectorValueIsRefused() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()
        let value = scratch.selector("alpha")

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--http", "19102", "--mount", value], in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: `--mount` takes a registered name: '\(value)'.",
            in: scratch, catalogBefore: before)
    }

    @Test("an unregistered --mount name is refused, exit 1")
    func mountUnregisteredNameIsRefused() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--http", "19103", "--mount", "ghost"], in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: no estate named 'ghost' is registered. Run `mootx01 db list`.",
            in: scratch, catalogBefore: before)
    }

    @Test("--mount values are checked in argv order: the first refused value is the one named")
    func mountValuesAreCheckedInArgvOrder() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        // `ghost` is first and unregistered. The selector after it would also be
        // refused, but the line must name `ghost`.
        let run = try await MultiEstateMountCLI.run(
            ["serve", "--http", "19104", "--mount", "ghost", "--mount", scratch.selector("alpha")], in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: no estate named 'ghost' is registered. Run `mootx01 db list`.",
            in: scratch, catalogBefore: before)
    }

    @Test("--mount names resolve against the install catalog even when --db attaches a transient estate")
    func mountNamesIgnoreTheDBSelection() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()
        // `--db <dir>/<name>` attaches a transient estate called `scratchy`. The name is
        // not registered, so `--mount scratchy` must be refused. A check against the
        // selected catalog would wrongly find the attached record.
        let transient = scratch.estates.appendingPathComponent("transient-dir/scratchy").path

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--db", transient, "--http", "19105", "--mount", "scratchy"], in: scratch)

        try MultiEstateMountCLI.expectServeRefusal(
            run,
            line: "mootx01 serve fatal: no estate named 'scratchy' is registered. Run `mootx01 db list`.",
            in: scratch, catalogBefore: before)
    }
}

#endif
