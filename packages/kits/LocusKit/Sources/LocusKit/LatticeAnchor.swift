import Foundation

// MARK: - LatticeAnchor

/// The lattice anchor for a drawer — a UDC classification code plus
/// optional Wikidata and facet enrichment. Every drawer carries one
/// per spec I-5 and § 5.8.
///
/// The four fields are already stored on `Drawer` directly. This type
/// promotes them into a single named value so `CaptureFrame` can pass
/// an anchor as a unit rather than as four parallel parameters.
///
/// `udcCode` is required at storage; the substrate enforces TEXT NOT
/// NULL DEFAULT ''. Non-emptiness at capture time is enforced by the verb
/// layer, not here. Optional fields are populated by the enrichment daemon
/// when absent; callers may supply them at capture time.
public struct LatticeAnchor: Sendable, Equatable, Codable {
    /// Primary UDC classification code (e.g. "547" for organic chemistry).
    public let udcCode: String
    /// Additional UDC codes for secondary topics, comma-separated.
    public let udcFacets: String?
    /// Wikidata Q-ID for the primary concept (e.g. "Q11351").
    public let wikidataQID: String?
    /// Additional Wikidata Q-IDs, comma-separated.
    public let wikidataQidsSecondary: String?

    public init(
        udcCode: String,
        udcFacets: String? = nil,
        wikidataQID: String? = nil,
        wikidataQidsSecondary: String? = nil
    ) {
        self.udcCode = udcCode
        self.udcFacets = udcFacets
        self.wikidataQID = wikidataQID
        self.wikidataQidsSecondary = wikidataQidsSecondary
    }

    /// Convenience initialiser for a bare UDC code with no enrichment —
    /// the common shape for content captured before the enrichment
    /// daemon has run.
    public static func udc(_ code: String) -> LatticeAnchor {
        LatticeAnchor(udcCode: code)
    }
}
