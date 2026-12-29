import Foundation
import GeniusLocusKit
import ModelRuntimeKit
import MootProductIdentity

public enum PreferredWorkerBuilder {
    /// Metadata setup precedes runtime availability, including receiving-only hosts.
    public static func configure(kit: GeniusLocusKit, handle: EstateHandle, settingsDirectory: URL) async throws {
        #if os(macOS)
        try await kit.setLocalExecutionInputProvider({ ProcessLocalExecutionEligibility.snapshot() }, for: handle)
        #endif
        if let configuration = try PreferredWorkerConfiguration.load(directory: settingsDirectory) {
            try await kit.configurePreferredWorker(configuration, for: handle)
        } else { await kit.clearPreferredWorkerConfiguration(for: handle) }
        #if os(macOS) && canImport(CoreAI)
        try await RuntimeMemoryPreference.apply(directory: MootProductIdentity.Storage.configurationDirectory,
            manager: ProcessModelRuntime.manager)
        #endif
    }
}
