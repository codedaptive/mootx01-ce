// DrainCommand+FactExtraction.swift
//
// `mootx01 drain`'s one build of the fact extractor (GENIUSLOCUSKIT_SPEC
// § DUTY_LIFECYCLE): it reads the estate's fact-extraction preferences, builds
// the extractor once, prints the no-extractor notice (ARIA_MCP_SPEC § 8.5.3)
// and activates the extractor when one was built. NuExtract builds only with an
// executable `mootai` beside the resolved executable; otherwise the in-process
// Apple extractor still builds when selected (MOOTX01_CLI_SPEC); the notice
// prints only when fact extraction is on and no extractor was found.
//
// macOS-only for the same reason as DrainCommand.

#if os(macOS)
import Foundation
import GeniusLocusKit
import FactExtractionKit
import MootFactExtractorActivation

extension DrainCommand {
    /// Activates fact extraction on `handle` for one drain. The full builder
    /// runs only when `executableURL` is set and an executable `mootai` sits
    /// beside it (`DrainMootAIAbsence.mootaiPresent`); otherwise an Apple
    /// selection builds the in-process Apple extractor
    /// (`FactExtractorBuilder.buildApple`) and any other selection builds
    /// nothing, so no `mootai` child is installed. With fact extraction on and
    /// no extractor built, the no-extractor notice prints and the lane stays
    /// owed. A storage or activation error is reported through `log` and never
    /// stops the drain. A NuExtract build installs its `mootai` child into
    /// `mootai`; production uses the process slot.
    static func activateFactExtraction(
        kit: GeniusLocusKit, handle: EstateHandle, settingsDirectory: URL, executableURL: URL?,
        mootai: ProcessModelRuntime.MootAIChildSlot = ProcessModelRuntime.mootaiChild,
        log: @escaping @Sendable (String) -> Void
    ) async {
        do {
            let factExtractionSetting = try await kit.provisionedPreference(.factExtraction, for: handle)
            let factExtractorSetting = try await kit.provisionedPreference(.factExtractor, for: handle)
            let chainPreferences = try await FactChainPreferences.read(from: try await kit.preferenceTable(for: handle))
            let factExtractor: (any FactExtractor)? = if let executableURL,
                DrainMootAIAbsence.mootaiPresent(executableURL: executableURL) {
                FactExtractorBuilder.build(
                    masterSetting: factExtractionSetting, extractorSetting: factExtractorSetting,
                    settingsDirectory: settingsDirectory, preferences: chainPreferences,
                    executableURL: executableURL, mootai: mootai,
                    jevKeySource: FactChainPreferences.liveJevKey(try await kit.preferenceTable(for: handle)))
            } else if factExtractorSetting == .apple {
                FactExtractorBuilder.buildApple(masterSetting: factExtractionSetting, log: log)
            } else {
                nil
            }
            if let line = NoFactExtractorNotice.line(
                command: "drain", masterSetting: factExtractionSetting, extractorBuilt: factExtractor != nil) {
                log(line)
            }
            guard let extractor = factExtractor else { return }
            let spec = extractor.spec
            _ = try await kit.activateFactExtractor(
                extractor, recipeID: "\(spec.providerID):\(spec.modelID):\(spec.modelVersion)", for: handle)
        } catch {
            log("mootx01 drain: fact extraction not activated — \(error); its lane stays owed")
        }
    }
}
#endif
