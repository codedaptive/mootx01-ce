// DreamCommand+PayModelBatches.swift
//
// DreamCommand.payModelBatches: the dreaming entry's bounded fact and lattice batches.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import NeuronKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import MootInstallerCore
import MootEstateOpen
import FactExtractionKit
import MootFactExtractorActivation
import MootProductIdentity
import Darwin

extension DreamCommand {
    /// Pays the dreaming entry's bounded fact and lattice batches, activating recall between them;
    /// a refused duty stamp passes up as `DreamDutyRefusal`, and an estate that closes under it
    /// logs the closed-estate line (ClosedEstateLine) and ends the run with `ExitCode.failure`.
    /// The builders install their sibling child into `mootai`, and the models they build load
    /// through that slot; production uses the process slot. The lines it writes itself go to `log`
    /// (stderr by default); the builders' own reason lines go to stderr.
    static func payModelBatches(
        kit: GeniusLocusKit, handle: EstateHandle, settingsDirectory: URL, executableURL: URL, now: Date,
        mootai: ProcessModelRuntime.MootAIChildSlot = ProcessModelRuntime.mootaiChild,
        log: @escaping @Sendable (String) -> Void = { Logging.stderr.log($0) }
    ) async throws {
        // `provisionedPreference` returns the key's default for an absent
        // value, so the errors it can raise are a storage error and, for an
        // estate no longer open, `estateNotOpen` (printed as the closed-estate
        // line, ClosedEstateLine); either is fatal here and never substituted
        // with a default, because a pass running on defaults the estate never
        // asked for would silently extract (or skip extracting) against its
        // configuration.
        let factExtractor: (any FactExtractor)?
        do {
            let factExtractionSetting = try await kit.provisionedPreference(
                .factExtraction, for: handle)
            let factExtractorSetting = try await kit.provisionedPreference(
                .factExtractor, for: handle)
            factExtractor = FactExtractorBuilder.build(
                masterSetting: factExtractionSetting,
                extractorSetting: factExtractorSetting,
                settingsDirectory: settingsDirectory,
                preferences: try await FactChainPreferences.read(from: try await kit.preferenceTable(for: handle)),
                executableURL: executableURL,
                mootai: mootai,
                jevKeySource: FactChainPreferences.liveJevKey(try await kit.preferenceTable(for: handle)))
            if let line = NoFactExtractorNotice.line(
                command: "dream", masterSetting: factExtractionSetting, extractorBuilt: factExtractor != nil) {
                log(line)
            }
        } catch {
            log(ClosedEstateLine.line(command: "dream", step: "fact-extraction preference read", error: error)
                ?? "mootx01 dream fatal: fact-extraction preference read failed: \(error)")
            throw ExitCode.failure
        }
        // Batch limits come from the same settings directory (§ DUTY_LIFECYCLE).
        await kit.configureDutyLimits(
            DutyLimits(settings: MootProductIdentity.Settings.load(configurationDirectory: settingsDirectory)),
            for: handle)
        if let extractor = factExtractor {
            try await Self.payFactExtractionBatch(extractor, kit: kit, handle: handle, now: now, log: log)
        }

        await RecallCompressionBuilder.activate(settingsDirectory: settingsDirectory,
                                                executableURL: executableURL, estate: handle, mootai: mootai)
        if let activation = LatticeScorerBuilder.build(settingsDirectory: settingsDirectory,
                                                       executableURL: executableURL, mootai: mootai) {
            do {
                try await kit.activateLatticeScorer(activation, for: handle)
                try await DreamDutyRefusal.passUp(.latticeScore) {
                    _ = try await kit.enqueueDuty(.latticeScore, in: handle, now: now)
                    _ = try await kit.drainDuty(.latticeScore, in: handle, now: now)
                }
            } catch {
                // A closed estate stops the run; a refusal or any other error passes up unchanged.
                try Self.stopIfEstateClosed(error, step: "lattice score", log: log)
                throw error
            }
        }
    }
}

#endif
