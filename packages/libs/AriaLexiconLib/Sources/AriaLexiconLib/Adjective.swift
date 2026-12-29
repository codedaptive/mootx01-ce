// Adjective.swift
//
// An adjective describes the noun and constrains a recall. There are
// four categories, fixed by spec invariant I-8. Every row carries a
// value in each category, whatever its storage shape. This file names
// the four categories and the trust category's seven values. The values
// of the other categories are bitmap layout (spec section 5.5) and are
// defined in LocusKit.

/// One of the four cross-noun adjective categories.
public enum Adjective: String, CaseIterable, Sendable, Codable {
    /// Where the row sits in the epistemic timeline.
    case state
    /// How the content was established.
    case trust
    /// How exposed the content may be.
    case sensitivity
    /// Whether the content may leave the access perimeter.
    case exportability
}

/// The seven named values of the `trust` category, each with the raw tier
/// LocusKit stores in the trust field of the adjective bitmap
/// (`bitmapRaw`). An undeclared raw names no value here: LocusKit's
/// `Trust` decode owns that mapping.
///
/// The cases are names only. There is no initialiser from a raw tier,
/// since decoding a raw is LocusKit's, and the type is not `Comparable`:
/// raw order is not a trust-strength order (`ambient`, raw 6, sorts above
/// `canonical`, raw 3; see LocusKit's `Trust`).
public enum TrustValue: String, CaseIterable, Sendable, Codable {
    /// Directly stated by the user.
    case verbatim
    /// Captured from a sensor or stream.
    case observed
    /// From a trusted federation peer.
    case imported
    /// From an authoritative external reference.
    case canonical
    /// Computed by the substrate.
    case derived
    /// A candidate the system generated.
    case proposed
    /// The trust tier for ambient-sample rows (LocusKit's `Trust`).
    case ambient

    /// The raw tier LocusKit's `Trust` stores in the adjective bitmap.
    public var bitmapRaw: Int {
        switch self {
        case .verbatim: 0
        case .observed: 1
        case .imported: 2
        case .canonical: 3
        case .derived: 4
        case .proposed: 5
        case .ambient: 6
        }
    }
}
