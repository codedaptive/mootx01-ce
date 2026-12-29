// MultiEstateMountDbTests.swift
//
// `mootx01 db mount <name>` (C1, here) and `mootx01 db unmount <name>` (C2,
// MultiEstateMountDbTests+Unmount.swift), MOOTX01_CLI_SPEC § 5.17. The runner is
// MultiEstateMountCLI.swift; the scratch area is MultiEstateMountScratch.swift.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

// MARK: - db mount and db unmount (C1, C2)

@Suite("MultiEstateMount: db mount and db unmount", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountDbTests {

    // MARK: C1 db mount

    @Test("db mount refuses a <dir>/<name> value: exit 1, one stderr line, catalog unchanged")
    func mountRefusesSelector() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()
        let value = scratch.selector("alpha")

        let run = try await MultiEstateMountCLI.run(["db", "mount", value], in: scratch)

        #expect(run.exit == 1)
        #expect(run.stdout == "")
        #expect(run.stderr == "`db mount` takes a registered name; register '\(value)' first with `mootx01 db register`.\n")
        let after = try scratch.catalogBytes()
        #expect(after == before)
    }

    @Test("db mount of an unregistered name: exit 1, one stderr line, catalog unchanged")
    func mountRefusesUnregistered() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(["db", "mount", "ghost"], in: scratch)

        #expect(run.exit == 1)
        #expect(run.stdout == "")
        #expect(run.stderr == "no estate named 'ghost' is registered. Run `mootx01 db list`.\n")
        let after = try scratch.catalogBytes()
        #expect(after == before)
    }

    @Test("db mount of an estate already mounted: exit 0, stdout says so, catalog unchanged")
    func mountAlreadyMountedIsANoOp() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("alpha")
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(["db", "mount", "alpha"], in: scratch)

        #expect(run.exit == 0)
        #expect(run.stdout == "Estate 'alpha' is already mounted.\n")
        #expect(run.stderr == "")
        let after = try scratch.catalogBytes()
        #expect(after == before)
    }

    @Test("db mount of the active estate: it is already mounted, exit 0, catalog unchanged")
    func mountActiveEstateIsAlreadyMounted() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        // The active estate has no estate.json in this scratch area. The
        // already-mounted check comes before the manifest check, so it still exits 0.
        let run = try await MultiEstateMountCLI.run(["db", "mount", "default"], in: scratch)

        #expect(run.exit == 0)
        #expect(run.stdout == "Estate 'default' is already mounted.\n")
        #expect(run.stderr == "")
        let after = try scratch.catalogBytes()
        #expect(after == before)
    }

    @Test("db mount of an estate with no estate.json: exit 1, the register text, nothing mounted")
    func mountRefusesMissingManifest() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()
        let directory = try scratch.directoryPath(of: "bare")

        let run = try await MultiEstateMountCLI.run(["db", "mount", "bare"], in: scratch)

        #expect(run.exit == 1)
        #expect(run.stdout == "")
        #expect(run.stderr == "no estate at \(directory): its estate.json is missing\n")
        let after = try scratch.catalogBytes()
        #expect(after == before)
        let reloaded = try scratch.load()
        #expect(reloaded.isMounted(name: "bare") == false)
    }

    @Test("db mount of a registered estate records the mount in the catalog")
    func mountRecordsTheMount() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }

        let run = try await MultiEstateMountCLI.run(["db", "mount", "alpha"], in: scratch)

        #expect(run.exit == 0)
        #expect(run.stdout == "Mounted estate 'alpha'. A running resident serves it from its next start.\n")
        #expect(run.stderr == "")
        let reloaded = try scratch.load()
        #expect(reloaded.mounted == ["default", "alpha"])
        #expect(reloaded.isMounted(name: "alpha"))
    }
}

#endif
