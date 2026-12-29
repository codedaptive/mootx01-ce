// MultiEstateMountListTests.swift
//
// C3: the `mootx01 db list` markers, MOOTX01_CLI_SPEC § 5.17. The runner is
// MultiEstateMountCLI.swift; the scratch area is MultiEstateMountScratch.swift.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

// MARK: - db list markers (C3)

@Suite("MultiEstateMount: db list markers", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountListTests {

    @Test("db list marks the active estate, each other mounted estate, and nothing else")
    func listMarksActiveAndMounted() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("alpha")
        let catalog = try scratch.load()
        let defaultDirectory = try scratch.directoryPath(of: "default")
        let alphaDirectory = try scratch.directoryPath(of: "alpha")
        let betaDirectory = try scratch.directoryPath(of: "beta")
        let bareDirectory = try scratch.directoryPath(of: "bare")
        let lines = [
            "Estates (default location \(catalog.defaultLocation.path)):",
            "  default (active)  \(defaultDirectory)",
            "  alpha (mounted)  \(alphaDirectory)",
            "  beta  \(betaDirectory)",
            "  bare  \(bareDirectory)",
        ]

        let run = try await MultiEstateMountCLI.run(["db", "list"], in: scratch)

        #expect(run.exit == 0)
        #expect(run.stdout == lines.map { $0 + "\n" }.joined())
        #expect(run.stderr == "")
    }

    @Test("after db open of a mounted estate, the old active estate is unmarked and another mounted estate keeps its marker")
    func listAfterActivationMarksOnlyStoredMounts() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("alpha")
        try scratch.setMounted("beta")
        try scratch.activate("alpha")
        let catalog = try scratch.load()
        let alphaDirectory = try scratch.directoryPath(of: "alpha")
        let defaultDirectory = try scratch.directoryPath(of: "default")
        let betaDirectory = try scratch.directoryPath(of: "beta")
        let bareDirectory = try scratch.directoryPath(of: "bare")
        // The default is not in the stored mounted list, so it is not mounted any more and
        // carries no marker. Beta is stored as mounted, so it keeps " (mounted)" wherever
        // it sits in the list.
        let lines = [
            "Estates (default location \(catalog.defaultLocation.path)):",
            "  alpha (active)  \(alphaDirectory)",
            "  default  \(defaultDirectory)",
            "  beta (mounted)  \(betaDirectory)",
            "  bare  \(bareDirectory)",
        ]

        let run = try await MultiEstateMountCLI.run(["db", "list"], in: scratch)

        #expect(run.exit == 0)
        #expect(run.stdout == lines.map { $0 + "\n" }.joined())
        #expect(run.stderr == "")
    }
}

#endif
