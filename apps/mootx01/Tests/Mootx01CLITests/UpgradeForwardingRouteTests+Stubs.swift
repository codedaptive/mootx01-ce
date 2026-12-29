// UpgradeForwardingRouteTests+Stubs.swift
//
// UpgradeForwardingRouteTests' stand-ins: the key custody provider, the install steps
// recorder, the Codex CLI runner and the release feed.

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
    /// An in-memory custody stub; it never writes db.key or reaches Keychain.
    final class Provider: @unchecked Sendable {
        private let lock = NSLock()
        private var observed: [EstateManifest.Encryption?] = []
        let key = Data(repeating: 0x2A, count: 32)
        var calls: [EstateManifest.Encryption?] { lock.withLock { observed } }

        /// Record the manifest posture at provision, returning fixed estate key bytes.
        func provide(_ record: EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin) {
            let posture = try? EstateCatalog.readManifest(of: record).encryption
            lock.withLock { observed.append(posture) }
            guard record.backend == .sqlite else {
                Issue.record("non-file estate key provider must never be called")
                throw CocoaError(.featureUnsupported)
            }
            return (key, .minted)
        }
    }

    /// Records what the install routine was asked to do, in place of the production steps:
    /// nothing is seeded, fetched, converged, re-tiered or restarted. `.agentsRestart` is
    /// recorded only after the routine's estate hook returned true, so seeing it proves the
    /// hook ran to completion.
    final class StepsRecorder: @unchecked Sendable {
        private let lock = NSLock()
        private var seen: [InstallConvergence.Step] = []
        private var factoryCalls: [(home: URL, binary: URL)] = []
        var steps: [InstallConvergence.Step] { lock.withLock { seen } }
        var homes: [URL] { lock.withLock { factoryCalls.map(\.home) } }
        var binaries: [URL] { lock.withLock { factoryCalls.map(\.binary) } }

        /// The factory bound to `UpgradeCommand.installStepsFactory`.
        var factory: @Sendable (URL, URL, [URL]) -> InstallConvergence.Steps {
            { home, binary, _ in
                self.lock.withLock { self.factoryCalls.append((home, binary)) }
                return InstallConvergence.Steps(
                    seedSettings: { self.record(.settingsDefaults) },
                    requiredModels: { self.record(.requiredModels); return true },
                    pluginPackages: { _ in self.record(.pluginPackages) },
                    permissionTiers: { self.record(.permissionTiers) },
                    restartAgents: { self.record(.agentsRestart) })
            }
        }

        private func record(_ step: InstallConvergence.Step) { lock.withLock { seen.append(step) } }
    }

    /// Stands in for the Codex CLI: records every invocation and answers `codex plugin list
    /// --json` with an empty installed list, so the refresh returns early. It never starts
    /// a process; the production runner is reached only when the seam is unbound.
    final class CodexRunnerStub: CodexPluginCLIRunning, @unchecked Sendable {
        private let lock = NSLock()
        private var seen: [(arguments: [String], home: URL)] = []
        var calls: [(arguments: [String], home: URL)] { lock.withLock { seen } }

        /// Record the invocation and return an empty plugin listing.
        func run(arguments: [String], homeDirectory: URL) -> String? {
            lock.withLock { seen.append((arguments, homeDirectory)) }
            return "{\"installed\":[]}"
        }
    }

    /// Counts the release feed requests the stub downloader answers.
    final class FeedStub: @unchecked Sendable {
        private let lock = NSLock()
        private var requested: [URL] = []
        var urls: [URL] { lock.withLock { requested } }

        /// A downloader whose feed names `tag` as the newest release.
        func downloader(tag: String) -> ReleaseDownloader {
            ReleaseDownloader(repo: "scratch/none", currentVersion: Mootx01.currentVersion,
                              fetchData: { url in
                self.lock.withLock { self.requested.append(url) }
                let response = HTTPURLResponse(url: url, statusCode: 200, httpVersion: nil, headerFields: nil)!
                return (Data("{\"tag_name\": \"\(tag)\"}".utf8), response)
            })
        }
    }
}
#endif
