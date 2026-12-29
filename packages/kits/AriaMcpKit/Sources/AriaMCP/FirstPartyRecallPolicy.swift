// FirstPartyRecallPolicy.swift
import LocusKit

/// The recall authority applied to one authenticated first-party call.
/// Sensitivity and exportability stay independent: exportability cannot widen
/// the sensitivity ceiling.
public struct FirstPartyRecallPolicy: Sendable, Equatable {
    public let maximumSensitivity: AdjectiveSensitivity
    public let exportability: FirstPartyRecallExportability

    public init(
        maximumSensitivity: AdjectiveSensitivity,
        exportability: FirstPartyRecallExportability
    ) {
        self.maximumSensitivity = maximumSensitivity
        self.exportability = exportability
    }

    /// Existing ordinary recall: elevated ceiling and no exportability filter.
    public static let noGrant = FirstPartyRecallPolicy(
        maximumSensitivity: .elevated,
        exportability: .any
    )

    /// This verified session's policy narrowed by the daemon authority's
    /// (`other`): the unlock one call receives.
    ///
    /// Sensitivity:
    /// - A session restricted to exportable material (the LAN session,
    ///   `restrictsRecallToExportable`) carries its own sensitivity cap, and
    ///   the result is the LOWER of that cap and the authority's sensitivity.
    ///   No grant lifts it: under a live `.secret` unlock it stays at its
    ///   `.elevated` cap.
    /// - An unrestricted session (the owner's local session) carries no cap of
    ///   its own. Its policy is the `.noGrant` default, which is not a ceiling
    ///   the owner chose, so it takes the authority's sensitivity (on the
    ///   Community path the live unlock grant, or `.elevated` with none).
    ///   Taking the minimum here would pin the owner at `.elevated` and no
    ///   grant could ever apply.
    ///
    /// A session is recognised as capped by its exportability because the
    /// verified context makes exactly one kind of session exportable-only:
    /// the restricted LAN session, built at (`.elevated`, exportable-only)
    /// (`FirstPartyProviderCallContext.init`). The owner session is `.noGrant`.
    ///
    /// Exportability is exportable-only when either side requires it.
    ///
    /// `AdjectiveSensitivity` is not `Comparable`; its raw values are ordered
    /// by tier (normal 0 < elevated 16 < restricted 32 < secret 48), so the
    /// lower tier is the lower raw value.
    func restricted(by other: Self) -> Self {
        let sessionIsCapped = exportability == .exportableOnly
        let sensitivity = sessionIsCapped
            && maximumSensitivity.rawValue < other.maximumSensitivity.rawValue
            ? maximumSensitivity : other.maximumSensitivity
        return Self(
            maximumSensitivity: sensitivity,
            exportability: exportability == .exportableOnly || other.exportability == .exportableOnly
                ? .exportableOnly : .any
        )
    }
}
