// ScenarioProfile.swift
//
// Preference signal carried alongside a tournament outcome
// (NEURONKIT_INTERFACE `ScenarioProfile`).
//
// `tournamentReport: TournamentReport?` is a runtime-only field.
// `TournamentReport` carries `any BranchHandle`, which is not `Codable`,
// so the field is excluded from JSON persistence via custom `CodingKeys`.
// The JSON wire shape therefore never contains a `tournamentReport` key.
// Callers may inspect `tournamentReport` in memory; it is not reconstructed
// on decode (NEURONKIT_INTERFACE `ScenarioProfile`). The tournament winner
// is advisory only (NEURONKIT_SPEC I-16).
//
// ScenarioProfile is a NeuronKit value type, not a LocusKit bitmap noun.
// NeuronKit never executes SQL (NEURONKIT_SPEC B-1).

import Foundation

/// Preference signal carried alongside a tournament outcome
/// (NEURONKIT_INTERFACE `ScenarioProfile`).
///
/// `tournamentReport` is a runtime-only field (not serialised to JSON):
/// see the file header for the Codable exclusion rationale.
public struct ScenarioProfile: Sendable, Equatable, Codable {

    /// Stable identifier — caller-supplied (NEURONKIT_SPEC § 2).
    public let profileID: UUID

    /// Human-readable name. Free-form.
    public let name: String

    /// Framing parameter snapshot. Stored as a stable JSON-shaped
    /// dictionary of string-keyed string values; the interface's
    /// `[String: Any]` is narrowed to `[String: String]` here for
    /// Codable conformance. Callers
    /// serialising structured data store the JSON-encoded payload as
    /// the value.
    public let framingParameters: [String: String]

    /// Caller-supplied per-signal scoring breakdown. Keys are signal names;
    /// values are their numeric scores.
    public let scoringBreakdown: [String: Double]

    /// User-tunable preference weights applied on top of the scoring
    /// breakdown.
    public let preferenceWeights: [String: Double]

    /// Caller-supplied instant; NeuronKit does not persist it. Its JSON form
    /// follows the caller's encoder date strategy; conformance tests use
    /// `.iso8601`.
    public let createdAt: Date

    /// Gates whether this profile's signals can be exported for
    /// tiny-model training.
    public let trainingEligible: Bool

    /// Tournament outcome attached at construction time. Runtime-only:
    /// excluded from JSON; `nil` after decode
    /// (NEURONKIT_INTERFACE `ScenarioProfile`). The winner is advisory
    /// only (NEURONKIT_SPEC I-16).
    public let tournamentReport: TournamentReport?

    // MARK: - Codable

    /// CodingKeys excludes `tournamentReport` because `TournamentReport`
    /// carries `any BranchHandle`, which is not `Codable`. The JSON wire
    /// shape is stable and does not contain that key.
    private enum CodingKeys: String, CodingKey {
        case profileID
        case name
        case framingParameters
        case scoringBreakdown
        case preferenceWeights
        case createdAt
        case trainingEligible
    }

    /// Decode from JSON. `tournamentReport` is always `nil` after decode —
    /// it is a runtime-only advisory value that is not part of the wire shape.
    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        profileID = try c.decode(UUID.self, forKey: .profileID)
        name = try c.decode(String.self, forKey: .name)
        framingParameters = try c.decode([String: String].self, forKey: .framingParameters)
        scoringBreakdown = try c.decode([String: Double].self, forKey: .scoringBreakdown)
        preferenceWeights = try c.decode([String: Double].self, forKey: .preferenceWeights)
        createdAt = try c.decode(Date.self, forKey: .createdAt)
        trainingEligible = try c.decode(Bool.self, forKey: .trainingEligible)
        tournamentReport = nil
    }

    // MARK: - Equatable

    /// Custom `Equatable` because `TournamentReport` embeds
    /// `any BranchHandle`, which is not `Equatable`. Two profiles are
    /// equal when all their persisted fields are equal; `tournamentReport`
    /// is excluded from equality (runtime-only, advisory).
    public static func == (lhs: ScenarioProfile, rhs: ScenarioProfile) -> Bool {
        lhs.profileID == rhs.profileID
            && lhs.name == rhs.name
            && lhs.framingParameters == rhs.framingParameters
            && lhs.scoringBreakdown == rhs.scoringBreakdown
            && lhs.preferenceWeights == rhs.preferenceWeights
            && lhs.createdAt == rhs.createdAt
            && lhs.trainingEligible == rhs.trainingEligible
    }

    /// Construct a profile with caller-supplied identity and creation time.
    public init(
        profileID: UUID,
        name: String,
        framingParameters: [String: String],
        scoringBreakdown: [String: Double],
        preferenceWeights: [String: Double],
        createdAt: Date,
        trainingEligible: Bool = false,
        tournamentReport: TournamentReport? = nil
    ) {
        self.profileID = profileID
        self.name = name
        self.framingParameters = framingParameters
        self.scoringBreakdown = scoringBreakdown
        self.preferenceWeights = preferenceWeights
        self.createdAt = createdAt
        self.trainingEligible = trainingEligible
        self.tournamentReport = tournamentReport
    }
}
