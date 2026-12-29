// FactExtractorBuilder+Apple.swift
//
// The one Apple Foundation Models path of `FactExtractorBuilder`: the `.apple`
// case of the builder's selection and the Apple-only build a caller with no
// resolved product executable uses (`buildApple`). The Apple extractor runs in
// process, so it needs neither the executable nor the `mootai` child.

import FactExtractionKit
import FoundationModels
import GeniusLocusKit
// The Apple Foundation Models extractor lives in a kit the Community edition
// does not carry, so the import is conditional and the two functions below
// answer "no Apple extractor here" when it is absent.
#if canImport(MootFoundationModelsKit)
import MootFoundationModelsKit
#endif

extension FactExtractorBuilder {
    /// The Apple extractor under the master gate, for a caller that has no
    /// product executable: nil when `masterSetting` is not `.on`, or when the
    /// Apple extractor is unavailable here (logged).
    package static func buildApple(
        masterSetting: EstatePreferenceValue,
        log: (String) -> Void
    ) -> (any FactExtractor)? {
        apple(masterSetting: masterSetting, available: appleExtractorAvailable,
              make: makeAppleExtractor, log: log)
    }

    /// The Apple extractor `make` returns, or nil: nil with no log when
    /// `masterSetting` is not `.on`; nil with the "selected but unavailable"
    /// line when `available` says no or `make` gives nothing.
    static func apple(
        masterSetting: EstatePreferenceValue,
        available: () -> Bool,
        make: () -> (any FactExtractor)?,
        log: (String) -> Void
    ) -> (any FactExtractor)? {
        guard masterSetting == .on else { return nil }
        guard available(), let extractor = make() else {
            log("mootx01: Apple Foundation Models fact extractor is selected but unavailable")
            return nil
        }
        return extractor
    }

    /// Whether this build can reach the Apple Foundation Models extractor at
    /// all. Without the kit there is nothing to ask, so the answer is no.
    static func appleExtractorAvailable() -> Bool {
#if canImport(MootFoundationModelsKit)
        SystemLanguageModel.default.availability == .available
#else
        false
#endif
    }

    /// nil when the kit is absent. The caller treats that the same way it
    /// treats a machine whose model is unavailable: it logs and returns no
    /// extractor rather than failing the build or the run.
    static func makeAppleExtractor() -> (any FactExtractor)? {
#if canImport(MootFoundationModelsKit)
        AppleFoundationFactExtractor.systemDefault()
#else
        nil
#endif
    }
}
