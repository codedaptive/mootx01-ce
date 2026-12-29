// UpgradeForwardingRouteTests+Run.swift
//
// UpgradeForwardingRouteTests' runner: the real `upgrade` entry with every seam bound to
// scratch state, and the stdout capture around it.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradeForwardingRouteTests {
    /// Run the real parameterless entry with every seam bound to scratch state: the custody
    /// stub as `keyProvider`, the scratch home, the recording install steps, the recording
    /// Codex runner and (optionally) a stub release feed.
    static func run(_ arguments: [String], scratch: Scratch, provider: Provider,
                    recorder: StepsRecorder, codex: CodexRunnerStub,
                    downloader: ReleaseDownloader? = nil) async throws {
        let command = try UpgradeCommand.parse(arguments)
        try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
            try await UpgradeCommand.$keyProvider.withValue({ try provider.provide($0) }) {
                try await UpgradeCommand.$homeDirectoryOverride.withValue(scratch.home) {
                    try await UpgradeCommand.$installStepsFactory.withValue(recorder.factory) {
                        try await UpgradeCommand.$codexPluginRunnerOverride.withValue(codex) {
                            try await UpgradeCommand.$releaseDownloaderOverride.withValue(downloader) {
                                try await command.run()
                            }
                        }
                    }
                }
            }
        }
    }

    static func runCapturingStdout(_ body: () async throws -> Void) async throws
        -> (thrown: UpgradeCommand.UpgradeFailure?, stdout: String) {
        let capture = await OutputRecording.capture(body)
        switch capture.result {
        case .success: return (nil, capture.stdout)
        case .failure(let failure as UpgradeCommand.UpgradeFailure): return (failure, capture.stdout)
        case .failure(let error): throw error
        }
    }
}
#endif
