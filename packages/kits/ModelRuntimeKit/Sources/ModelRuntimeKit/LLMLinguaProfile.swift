import Foundation

/// The two selected LLMLingua-2 packages. Assets stay outside the executable;
/// each asset's admission charge is the measured-peak receipt beside it.
public enum LLMLinguaProfile: String, Sendable, CaseIterable {
    case mbert
    case xlmr

    /// The Core AI architecture name a descriptor for this profile carries.
    public var coreAIArchitecture: String { "llmlingua2-\(rawValue)-coreai" }

    /// Automatic preference, before runtime admission. nil means no automatic
    /// LLMLingua profile is selected (desktop physical memory of 16 GiB or less).
    /// On iOS the result is always `.mbert`; `physicalMemoryBytes` is not read.
    /// Current desktop bands: up to 16 GiB, nil; above 16 GiB up to 24 GiB, `.mbert`;
    /// above 24 GiB, `.xlmr`. This source records no measurement behind these
    /// thresholds. The measured-peak receipts in the header are per-asset admission
    /// charges and are not evidence for the bands.
    public static func automatic(physicalMemoryBytes: UInt64, isIOS: Bool) -> Self? {
        if isIOS { return .mbert }
        let gib: UInt64 = 1_024 * 1_024 * 1_024
        if physicalMemoryBytes <= 16 * gib { return nil }
        if physicalMemoryBytes <= 24 * gib { return .mbert }
        return .xlmr
    }
}
