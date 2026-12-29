import Foundation
import PersistenceKit

/// Stable on-disk GLK estate format identity.
///
/// This is deliberately independent of package releases and the additive
/// composite schema version. Historical migration capsules use it to declare
/// their source and target floors; the current runtime uses it only to refuse
/// an estate that has not yet reached the format it knows how to serve.
public struct EstateFormatVersion: Sendable, Codable, Hashable, Comparable,
    CustomStringConvertible
{
    public let major: Int
    public let minor: Int

    public init(major: Int, minor: Int) {
        self.major = major
        self.minor = minor
    }

    public static let v1_0 = EstateFormatVersion(major: 1, minor: 0)
    public static let v1_1 = EstateFormatVersion(major: 1, minor: 1)
    /// Format 1.2: the corpus_index_state composition_policy column. CorpusKit's
    /// checkpoint ladder adds that column at open.
    public static let v1_2 = EstateFormatVersion(major: 1, minor: 2)
    /// Format 1.3: the drawers distilled_source_digest column (LocusKit schema v18).
    public static let v1_3 = EstateFormatVersion(major: 1, minor: 3)
    /// Format 1.4: the retired index composition policy was a stored estate
    /// setting (LocusKit manifest key `index_composition_policy`).
    public static let v1_4 = EstateFormatVersion(major: 1, minor: 4)
    /// Format 1.5: the schema-version ledger carries the vector tier under
    /// its SynapseKit ids (`SynapseKit`, `SynapseKitClaims`).
    public static let v1_5 = EstateFormatVersion(major: 1, minor: 5)
    /// Format 1.6: the retired `corpus_index_state.composition_policy` column
    /// is absent (CorpusKit checkpoint schema v4).
    public static let v1_6 = EstateFormatVersion(major: 1, minor: 6)
    /// Format 1.7: the whole-record float rows (`vectors` kind 1) and the
    /// `hnsw_graph` rows are absent; a fresh estate is born without them.
    public static let v1_7 = EstateFormatVersion(major: 1, minor: 7)
    /// Format 1.8: the `fact_extraction` toggle (a preferences-table row) is
    /// recorded per estate as `"on"` rather than inferred from an absent row,
    /// so an operator's opt-out survives a change to the default.
    public static let v1_8 = EstateFormatVersion(major: 1, minor: 8)
    /// Format 1.9: the consolidation, contradiction_sweep,
    /// cross_encoder_routing, maintenance and adaptive_recall preferences are
    /// stored as "on", and the recall_ratings table exists.
    public static let v1_9 = EstateFormatVersion(major: 1, minor: 9)
    /// Format 1.10: keyed matrix records; no legacy snapshot is stored.
    public static let v1_10 = EstateFormatVersion(major: 1, minor: 10)
    /// Format 1.11: local derivation results, accepted pointers, and fact bindings.
    public static let v1_11 = EstateFormatVersion(major: 1, minor: 11)
    public static let v1_12 = EstateFormatVersion(major: 1, minor: 12)
    public static let v1_13 = EstateFormatVersion(major: 1, minor: 13)
    public static let v1_14 = EstateFormatVersion(major: 1, minor: 14)
    /// Format 1.15: LocusKit schema v22, `kg_facts.template_bitmap` (ADR-037).
    public static let v1_15 = EstateFormatVersion(major: 1, minor: 15)
    /// Format 1.16: GeniusLocusKitDerivations schema v2,
    /// `derivation_results.quality_rank` (this device's acceptance rank per result).
    public static let v1_16 = EstateFormatVersion(major: 1, minor: 16)
    /// Format 1.17: the grants table's `scope_json` and `lifetime_json` hold
    /// the type-tagged wire form with an ISO-8601 millisecond `until` deadline
    /// in both ports; no schema change.
    public static let v1_17 = EstateFormatVersion(major: 1, minor: 17)
    /// Format 1.18: every CorpusKit tombstone in `corpus_index_state` written
    /// before CorpusKit recorded bit 16 (`sharedRowsRetained`) carries it, so
    /// CorpusKit's release sweep deletes the shared-family vector rows such a
    /// removal kept; no schema change.
    public static let v1_18 = EstateFormatVersion(major: 1, minor: 18)
    /// Format 1.19: an estate stamped 1.19 declares its at-rest posture only by
    /// an owner's choice. A stamp below 1.19 may carry a plaintext declaration
    /// that an earlier build wrote for a database file that did not exist yet;
    /// mootx01's upgrade step repairs that. GeniusLocusKit reads no posture from
    /// the stamp; the 1.18 to 1.19 hop writes the stamp and nothing else; no
    /// schema change.
    public static let v1_19 = EstateFormatVersion(major: 1, minor: 19)
    public static let current = v1_19

    public static func < (lhs: Self, rhs: Self) -> Bool {
        (lhs.major, lhs.minor) < (rhs.major, rhs.minor)
    }

    public var description: String { "\(major).\(minor)" }
}
