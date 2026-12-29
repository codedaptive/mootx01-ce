// CorpusContentConfiguration.swift
// The validated (mode, index-unit) configuration.

/// Validated (mode, index-unit) configuration: the constructor-time gate
/// that rejects invalid combinations BEFORE anything is written. Every
/// engine indexes one composition: the content plus its `ssc_facts`
/// supplement.
public struct CorpusContentConfiguration: Sendable, Equatable {
    public let mode: CorpusOperatingMode
    public let indexUnit: CorpusIndexUnitPolicy

    /// Validates the combination:
    ///   - attached + passages → `attachedModeViolation` (passage
    ///     production, passage identities, and legacy chunk APIs are dark
    ///     in attached mode);
    ///   - a non-positive token budget → `invalidConfiguration`.
    public init(
        mode: CorpusOperatingMode,
        indexUnit: CorpusIndexUnitPolicy
    ) throws {
#if CORPUSKIT_STANDALONE_PASSAGES
        switch (mode, indexUnit) {
        case (.attached, .tokenWindows):
            throw CorpusKitError.attachedModeViolation(
                "attached mode indexes whole Drawers only — passage "
                + "configuration is standalone-only and must be rejected before writing")
        case (_, .tokenWindows(let window, _)) where window <= 0:
            throw CorpusKitError.invalidConfiguration(
                "passage windows require a positive token window, got \(window)")
        case (_, .tokenWindows(let window, let overlap))
            where overlap < 0 || overlap >= window:
            throw CorpusKitError.invalidConfiguration(
                "passage overlap must be non-negative and smaller than the "
                + "window (window=\(window), overlap=\(overlap))")
        default:
            break
        }
#else
        // The GLK/MOOTx01 build has only one representable index unit. Keep
        // the mode parameter because standalone whole-content CorpusKit and
        // attached GLK share the canonical engine.
        _ = mode
#endif
        self.mode = mode
        self.indexUnit = indexUnit
    }

    /// Whether canonical-content mutation (put/remove) is permitted through
    /// CorpusKit. False in attached mode — removal authority is GLK/LocusKit
    /// verbs and source changes.
    public var allowsContentMutation: Bool { mode == .standalone }
}
