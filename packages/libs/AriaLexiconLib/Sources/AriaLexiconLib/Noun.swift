// Noun.swift
//
// The language has one noun, the Drawer, the atomic unit of memory. The
// architecture spec's storage taxonomy (section 4.1) calls every storage
// shape a noun. Here only the drawer is one. The other shapes are facets
// of the drawer or the residue of verbs acting on it. This file names
// every shape and records each shape's role relative to the drawer.

/// A storage shape the substrate persists. The Drawer is the noun of
/// the language; the rest are its rungs, structure about it, or the
/// products of verbs.
public enum Noun: String, CaseIterable, Sendable, Codable {
    case drawer
    case tunnel
    case kgFact
    case vector
    case diaryEntry
    case proposal
    case association
    case learnedReference

    /// The one noun of the language. Consumers think in drawers.
    public static let primary: Noun = .drawer

    /// Maps this shape to its role; the partition is 1 primary, 2 rung, 3 structure, 2 product.
    public var role: NounRole {
        switch self {
        case .drawer:
            return .primary
        case .kgFact, .vector:
            return .rung
        case .tunnel, .diaryEntry, .association:
            return .structure
        case .proposal, .learnedReference:
            return .product
        }
    }
}

/// A storage shape's relationship to the drawer.
public enum NounRole: String, CaseIterable, Sendable, Codable {
    /// The drawer itself, the noun of the language.
    case primary
    /// A representation of the drawer's content (a rung).
    case rung
    /// An edge or event about drawers.
    case structure
    /// What a verb leaves behind.
    case product
}
