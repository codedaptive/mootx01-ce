import Foundation

/// Result of a `VectorStore.findNearest` call: one matched item,
/// the Hamming distance from the probe engram to the stored engram,
/// and the model that produced the stored engram (spec I-4: every
/// vector is tagged with the model that produced it; the same tag
/// is carried back on every match).
///
/// `VectorMatch` conforms to `Comparable` ordered by `distance`
/// ascending — smaller distance is "closer," so a sorted array of
/// matches reads near → far from front to back. Its own `<` breaks
/// distance ties by `itemID` ascending. That is a local comparator, not
/// the store's result order: `findNearest` returns matches in the
/// engines' (distance, vecHash, key) order (SPEC B-6), which can differ
/// from `itemID` order on ties.
///
/// `Sendable` — value type, safe across actor boundaries.
public struct VectorMatch: Sendable, Comparable, Equatable {
    /// The item this match refers to (drawer UUID or chunk UUID string).
    public let itemID: String

    /// Distance from the probe to the stored vector. For binary matches
    /// this is the Hamming distance in the inclusive range 0…256 (0 means
    /// identical engrams; 256 means bit-inverses). For RI-representation
    /// matches (`findNearestRIRepresentation`) it is the cosine distance
    /// scaled by 10 000 and rounded.
    public let distance: Int

    /// Stable model identifier of the embedding that produced the
    /// stored engram (spec I-4). Callers can read this to confirm
    /// they got a match against the model they asked for.
    public let modelID: String

    /// Shadow-swap generation tag of the row that produced this match.
    /// Equals the model's serving_generation at query time. Callers can
    /// verify this matches the expected generation after a swap completes.
    public let generation: Int64

    /// Metric-native similarity in [0, 1] when the producing metric is
    /// not Hamming (Jaccard). nil for Hamming matches — their
    /// score is derived from `distance` by the caller ((256-d)/256), and
    /// `distance` remains the ordering key in both cases (additive-only
    /// rule: defaulted so existing memberwise callers do not break).
    public let score: Double?

    public init(itemID: String, distance: Int, modelID: String, generation: Int64,
                score: Double? = nil) {
        self.itemID = itemID
        self.distance = distance
        self.modelID = modelID
        self.generation = generation
        self.score = score
    }

    public static func < (lhs: VectorMatch, rhs: VectorMatch) -> Bool {
        if lhs.distance != rhs.distance { return lhs.distance < rhs.distance }
        return lhs.itemID < rhs.itemID
    }
}
