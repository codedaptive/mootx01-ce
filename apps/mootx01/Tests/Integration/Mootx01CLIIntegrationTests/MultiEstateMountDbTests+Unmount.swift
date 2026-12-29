// MultiEstateMountDbTests+Unmount.swift
//
// MultiEstateMountDbTests, C2: `mootx01 db unmount <name>` refusals, no-ops and removal.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension MultiEstateMountDbTests {

    // MARK: C2 db unmount

    @Test("db unmount refuses a <dir>/<name> value: exit 1, one stderr line, catalog unchanged")
    func unmountRefusesSelector() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()
        let value = scratch.selector("alpha")

        let run = try await MultiEstateMountCLI.run(["db", "unmount", value], in: scratch)

        #expect(run.exit == 1)
        #expect(run.stdout == "")
        #expect(run.stderr == "`db unmount` takes a registered name: '\(value)'.\n")
        let after = try scratch.catalogBytes()
        #expect(after == before)
    }

    @Test("db unmount of an unregistered name: exit 1, one stderr line, catalog unchanged")
    func unmountRefusesUnregistered() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(["db", "unmount", "ghost"], in: scratch)

        #expect(run.exit == 1)
        #expect(run.stdout == "")
        #expect(run.stderr == "no estate named 'ghost' is registered. Run `mootx01 db list`.\n")
        let after = try scratch.catalogBytes()
        #expect(after == before)
    }

    @Test("db unmount of the active estate is refused: it is always mounted")
    func unmountRefusesActiveEstate() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let before = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(["db", "unmount", "default"], in: scratch)

        #expect(run.exit == 1)
        #expect(run.stdout == "")
        #expect(run.stderr == "'default' is the active estate and is always mounted; make another estate active with `mootx01 db open` first.\n")
        let after = try scratch.catalogBytes()
        #expect(after == before)
    }

    @Test("db unmount of an estate that is not mounted: exit 0, stdout says so, nothing changes")
    func unmountNotMountedIsANoOp() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }

        let run = try await MultiEstateMountCLI.run(["db", "unmount", "alpha"], in: scratch)

        #expect(run.exit == 0)
        #expect(run.stdout == "Estate 'alpha' is not mounted.\n")
        #expect(run.stderr == "")
        let reloaded = try scratch.load()
        #expect(reloaded.mounted == ["default"])
    }

    @Test("db unmount of a mounted estate: exit 0, the mount is removed from the catalog")
    func unmountRemovesTheMount() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("alpha")

        let run = try await MultiEstateMountCLI.run(["db", "unmount", "alpha"], in: scratch)

        #expect(run.exit == 0)
        #expect(run.stdout == "Unmounted estate 'alpha'. A running resident stops serving it at its next start.\n")
        #expect(run.stderr == "")
        let reloaded = try scratch.load()
        #expect(reloaded.mounted == ["default"])
        #expect(reloaded.isMounted(name: "alpha") == false)
    }
}

#endif
