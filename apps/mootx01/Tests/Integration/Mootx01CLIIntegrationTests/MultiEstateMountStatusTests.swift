// MultiEstateMountStatusTests.swift
//
// C5: the `Recorded mounts:` section of `mootx01 status`, MOOTX01_CLI_SPEC § 5.17. The
// runner is MultiEstateMountCLI.swift; the scratch area is MultiEstateMountScratch.swift.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

// MARK: - status recorded mounts (C5)

@Suite("MultiEstateMount: status recorded mounts", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountStatusTests {

    /// `status` probes the machine (launchd, the resident port, the wired clients),
    /// so it gets a longer timeout than the catalog commands.
    private static let statusTimeout: Duration = .seconds(120)

    @Test("status lists the recorded mounts after the active estate, the active one first")
    func statusListsRecordedMounts() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("alpha")

        let run = try await MultiEstateMountCLI.run(["status"], in: scratch, timeout: Self.statusTimeout)

        #expect(!run.timedOut)
        #expect(run.exit == 0)
        let lines = run.stdout.components(separatedBy: "\n")
        #expect(MultiEstateMountCLI.recordedMountBlock(in: run.stdout) == ["  default (active)", "  alpha"])
        // The section sits after the active-estate block and before the wired clients.
        let active = lines.firstIndex(of: "Active estate: default")
        let heading = lines.firstIndex(of: "Recorded mounts:")
        let wired = lines.firstIndex(of: "Wired clients:")
        #expect(active != nil && heading != nil && wired != nil)
        if let active, let heading, let wired {
            #expect(active < heading && heading < wired)
        }
    }

    @Test("status with only the default mounted lists the default alone")
    func statusListsDefaultAlone() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }

        let run = try await MultiEstateMountCLI.run(["status"], in: scratch, timeout: Self.statusTimeout)

        #expect(!run.timedOut)
        #expect(MultiEstateMountCLI.recordedMountBlock(in: run.stdout) == ["  default (active)"])
    }

    @Test("status omits the recorded-mounts section when there is no catalog")
    func statusOmitsSectionWithoutCatalog() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try FileManager.default.removeItem(at: EstateCatalog.catalogURL)

        let run = try await MultiEstateMountCLI.run(["status"], in: scratch, timeout: Self.statusTimeout)

        #expect(!run.timedOut)
        #expect(!run.stdout.contains("Recorded mounts:"))
    }
}

#endif
