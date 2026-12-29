// EstatePreferenceValue.swift
//
// The states of the estate-preference vocabulary in EstatePreferenceKey.swift.

// MARK: - EstatePreferenceValue

/// The states of an estate preference. On/off switches use `.on` and `.off`;
/// the `fact_extractor` key uses `.nuextract` and `.apple`. Round-trips
/// through `EstatePreferenceValue(rawValue:)`.
public enum EstatePreferenceValue: String, Sendable, Equatable, CaseIterable {
    /// The switch is enabled. Default for the five seeded switches when absent.
    case on
    /// The switch is disabled; the consumer of that key skips its work.
    case off
    /// Use the NuExtract model for fact extraction. Default for `fact_extractor`.
    case nuextract
    /// Use the Apple on-device model for fact extraction.
    case apple
}
