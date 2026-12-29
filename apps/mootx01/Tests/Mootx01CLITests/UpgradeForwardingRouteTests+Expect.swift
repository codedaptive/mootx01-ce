// UpgradeForwardingRouteTests+Expect.swift
//
// UpgradeForwardingRouteTests' route checks: custody forwarded, and a declaration repair
// that failed closed.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradeForwardingRouteTests {
    /// Assert a route failed closed on a declaration the real removal could not remove: it threw
    /// the refresh-manifest step's typed failure carrying the catalog's own removal error
    /// (`EstateCatalogError.unwritableCatalog` for estate.json, S-134), printed the shared failure
    /// line naming the estate and its directory, asked for no key, left estate.json byte-for-byte
    /// as found with no db.key or database file beside it, and stopped the install routine
    /// before its restart.
    static func expectDeclarationRepairFailedClosed(
        _ outcome: (thrown: UpgradeCommand.UpgradeFailure?, stdout: String), _ scratch: Scratch, _ provider: Provider,
        _ recorder: StepsRecorder, manifestBefore: Data, sourceLocation: SourceLocation = #_sourceLocation
    ) throws {
        var failedClosed = false
        if case .estateStep(.refreshManifest, .thrown(let error))? = outcome.thrown,
           case .unwritableCatalog(let url, _)? = error as? EstateCatalogError,
           url.lastPathComponent == "estate.json" { failedClosed = true }
        #expect(failedClosed, "a failed declaration removal must fail the refresh-manifest step; threw \(String(describing: outcome.thrown))",
                sourceLocation: sourceLocation)
        // The catalog may name the directory through /var or its resolved /private/var form.
        let directory = scratch.record.directory
        let prefixes = [directory.path, directory.resolvingSymlinksInPath().path].map {
            "stale plaintext declaration not repaired for estate '\(scratch.record.name)' at \($0): "
        }
        #expect(outcome.stdout.split(separator: "\n").contains { line in prefixes.contains { line.contains($0) } },
                "the route must print the shared declaration-repair failure line; printed:\n\(outcome.stdout)",
                sourceLocation: sourceLocation)
        #expect(provider.calls.isEmpty, "a failed removal must provide no key", sourceLocation: sourceLocation)
        #expect(try Data(contentsOf: scratch.record.manifestURL) == manifestBefore,
                "a failed removal must leave estate.json unchanged", sourceLocation: sourceLocation)
        #expect(!FileManager.default.fileExists(atPath: directory.appendingPathComponent("db.key").path),
                sourceLocation: sourceLocation)
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent, sourceLocation: sourceLocation)
        #expect(!recorder.steps.contains(.agentsRestart),
                "the install routine must stop before its restart", sourceLocation: sourceLocation)
    }

    /// Assert a route ended with the stub asked for the key exactly once, the manifest still
    /// declaring encrypted, no key file and no database written, and the install routine
    /// run on the scratch home to its last step (which the routine reaches only after the
    /// estate hook, every estate step included, returned true).
    static func expectCustodyForwarded(_ scratch: Scratch, _ provider: Provider, _ recorder: StepsRecorder,
                                       sourceLocation: SourceLocation = #_sourceLocation) throws {
        try #require(provider.calls.count == 1,
                     "this route must hand its key provider to the manifest refresh, not nil", sourceLocation: sourceLocation)
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .encrypted, sourceLocation: sourceLocation)
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path),
                sourceLocation: sourceLocation)
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent, sourceLocation: sourceLocation)
        #expect(recorder.steps == [.settingsDefaults, .requiredModels, .pluginPackages, .permissionTiers, .agentsRestart],
                "the install routine must run to its restart, after the estate hook", sourceLocation: sourceLocation)
        #expect(recorder.homes.map(\.standardizedFileURL) == [scratch.home.standardizedFileURL],
                "the install steps must be built for the scratch home", sourceLocation: sourceLocation)
        #expect(recorder.binaries.allSatisfy { $0.standardizedFileURL.path.hasPrefix(scratch.home.standardizedFileURL.path) },
                "the install steps must target a binary under the scratch home", sourceLocation: sourceLocation)
    }
}
#endif
