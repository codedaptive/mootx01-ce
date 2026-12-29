// EstatePreferenceKey.swift
//
// The generic estate-preference vocabulary: the USER-OWNED switches a user
// can turn off per estate, each stored as a plain string in the estate
// preferences table's setting row named by its raw value (`EstateSettingKeys`).
// `GeniusLocusKit.provisionPreference(_:_:for:now:)` writes a preference;
// `GeniusLocusKit.provisionedPreference(_:for:)` reads it back.
//
// The five seeded switches are ON unless the row holds `"off"`;
// `fact_extraction` and the two chest switches are OFF unless it holds `"on"`.
// This inverts the fail-quiet contract of the optimizer-provisioned manifest members
// (`provisionDoorConfig`, `provisionRecallTuning`, `provisionLaneWeights`,
// `provisionEmbeddingProvider`) and of `provisionModesConfig`, where absent
// means nil or the spec default. Here absent means the key's `defaultValue`: ON for
// the five seeded switches, OFF for `fact_extraction` and the two chest
// switches, `nuextract` for `fact_extractor`. The seeding capsules write the
// value explicitly (`"on"` for the five seeded switches, `"off"` for
// `fact_extraction`) so a later default change
// cannot silently flip an estate already in use. A stored value that is
// neither in `key.allowedValues` also reads as `key.defaultValue` — the same
// fail-quiet contract `provisionedDoorConfig` applies to unrecognised JSON.

// MARK: - EstatePreferenceKey

/// The estate-wide preferences a user can configure. Every key reads as its
/// `defaultValue` when absent or when the row holds an unrecognised string.
///
/// The raw value is the preferences-table setting key the preference is
/// stored under.
public enum EstatePreferenceKey: String, CaseIterable, Sendable {
    /// The estate's fact-extraction switch; off when absent. Seeded `"off"` on
    /// populated estates by the migration capsule (GENIUSLOCUSKIT_SPEC I-27).
    /// The fact-extraction gate does not read it, so a stored `"on"` never
    /// opens it: the gate reads `feature_preference.fact-extraction`
    /// (`factExtractionPermitted(for:)`).
    case factExtraction = "fact_extraction"
    /// Whether the consolidation daemon runs.
    case consolidation
    /// Whether the contradiction sweep runs.
    case contradictionSweep = "contradiction_sweep"
    /// Whether the cross-encoder recall route may fire. The same string as
    /// `crossEncoderRoute.preferenceKey`, which the recall router reads through
    /// `provisionedRecallRoutePreferences(for:)`.
    case crossEncoderRouting = "cross_encoder_routing"
    /// Whether the maintenance daemon runs.
    case maintenance
    /// Whether adaptive recall may adjust the recall recipe.
    case adaptiveRecall = "adaptive_recall"
    /// Which extractor the fact-extraction duty uses: `nuextract` (default) or
    /// `apple`.
    case factExtractor = "fact_extractor"
    /// ADR-027 D2: the contradiction hunt's third candidate lane, a probe's
    /// container-mates. Off by default and never seeded: a benchmark measured
    /// it off and on against one artifact set.
    case chestContradictionCandidates = "chest_contradiction_candidates"
    /// ADR-027 D3: the recall diversity rerank treats two candidates in one
    /// container as one topic. Off by default and never seeded; a call may
    /// override it (`GLKRecallRequest.chestDiversity`).
    case chestRecallDiversity = "chest_recall_diversity"

    /// The values this key accepts. The switches take on/off; the
    /// extractor choice takes the engine names.
    public var allowedValues: [EstatePreferenceValue] {
        self == .factExtractor ? [.nuextract, .apple] : [.on, .off]
    }

    /// What an absent or unrecognised stored value reads as: on for the
    /// five seeded switches, off for `fact_extraction` and the two chest
    /// switches, `nuextract` for the extractor choice.
    public var defaultValue: EstatePreferenceValue {
        switch self {
        case .factExtractor: return .nuextract
        case .factExtraction, .chestContradictionCandidates, .chestRecallDiversity: return .off
        default: return .on
        }
    }
}
