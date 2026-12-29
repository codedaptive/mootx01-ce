// CommunityResidentMain+ModelRuntime.swift
// The resident configuration with the estate's model activations.

import Foundation
import AriaResident
import GeniusLocusKit
import MootFactExtractorActivation
import MootProductIdentity

/// Composition shared by the daemon transport and its headless product host.
/// Uses the estate already owned by CommunityEstateHost.
extension CommunityResidentMain {
    /// The resident configuration with the estate's model activations:
    /// recall compression, the lattice scorer and the fact extractor factory.
    /// All three install the process's `mootai` child, which runs their models,
    /// from the `mootai` beside `executableURL`, the installed executable, whose
    /// install directory's share is where fact extraction looks for an
    /// installed NuExtract.
    public static func modelRuntimeConfiguration(
        host: CommunityEstateHost,
        settingsDirectory: URL,
        executableURL: URL
    ) async throws -> AriaResident.ResidentConfig {
        let handle = try await host.handle()
        let kit = host.kit
        try await PreferredWorkerBuilder.configure(
            kit: kit, handle: handle, settingsDirectory: settingsDirectory)
        await RecallCompressionBuilder.activate(settingsDirectory: settingsDirectory, executableURL: executableURL, estate: handle)
        if let scorer = LatticeScorerBuilder.build(settingsDirectory: settingsDirectory, executableURL: executableURL) {
            try await kit.activateLatticeScorer(scorer, for: handle)
        }
        let settings = MootProductIdentity.Settings.load(configurationDirectory: settingsDirectory)
        return AriaResident.ResidentConfig(
            port: 4242,
            maxBodyBytes: AriaResident.httpMaxBodyBytes(env: ProcessInfo.processInfo.environment),
            brainTickMs: AriaResident.brainTickMs(env: ProcessInfo.processInfo.environment),
            monitoringPollMs: AriaResident.monitoringPollMs(env: ProcessInfo.processInfo.environment),
            statsStorePath: nil,
            factExtractorFactory: {
                do {
                    let master = try await kit.provisionedPreference(.factExtraction, for: handle)
                    let selected = try await kit.provisionedPreference(.factExtractor, for: handle)
                    let preferences = try await FactChainPreferences.read(from: try await kit.preferenceTable(for: handle))
                    return FactExtractorBuilder.build(masterSetting: master, extractorSetting: selected,
                        settingsDirectory: settingsDirectory, preferences: preferences,
                        executableURL: executableURL,
                        jevKeySource: FactChainPreferences.liveJevKey(try await kit.preferenceTable(for: handle)))
                } catch {
                    let message = "mootx01-daemon: cannot read fact extraction preferences: \(error)\n"
                    try? FileHandle.standardError.write(contentsOf: Data(message.utf8))
                    return nil
                }
            },
            factExtractionCadenceSeconds: TimeInterval(settings.dutyFactExtractionCadenceSeconds),
            dutyLimits: DutyLimits(settings: settings))
    }
}
