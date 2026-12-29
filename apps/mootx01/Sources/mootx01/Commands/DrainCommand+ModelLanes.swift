// DrainCommand+ModelLanes.swift
//
// macOS-only for the same reason as DrainCommand.

#if os(macOS)
import Foundation
import GeniusLocusKit
import MootFactExtractorActivation

extension DrainCommand {
    /// Activates the model lanes on `handle` for one drain, installing any
    /// `mootai` child into `mootai`; production uses the process slot.
    static func activateModelLanes(
        kit: GeniusLocusKit, handle: EstateHandle, settingsDirectory: URL, executableURL: URL?,
        mootai: ProcessModelRuntime.MootAIChildSlot = ProcessModelRuntime.mootaiChild,
        log: @escaping @Sendable (String) -> Void
    ) async throws {
        if DrainMootAIAbsence.mootaiPresent(executableURL: executableURL), let executableURL {
            await RecallCompressionBuilder.activate(settingsDirectory: settingsDirectory,
                                                    executableURL: executableURL, estate: handle, mootai: mootai)
            if let activation = LatticeScorerBuilder.build(settingsDirectory: settingsDirectory,
                                                           executableURL: executableURL, mootai: mootai) {
                try await kit.activateLatticeScorer(activation, for: handle)
            }
        } else {
            await RecallCompressionBuilder.activate(
                settingsDirectory: settingsDirectory, executableURL: executableURL, estate: handle,
                mootai: mootai, inProcessOnly: true)
            let factLaneOwed = (try? await kit.provisionedPreference(.factExtractor, for: handle)) != .apple
            log(DrainMootAIAbsence.line(executableURL: executableURL, factLaneOwed: factLaneOwed))
        }
        await activateFactExtraction(kit: kit, handle: handle, settingsDirectory: settingsDirectory,
                                     executableURL: executableURL, mootai: mootai, log: log)
    }
}
#endif
