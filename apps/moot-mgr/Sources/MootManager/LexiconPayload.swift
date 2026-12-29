// LexiconPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

// MARK: - LexiconPayload (GET /api/lexicon)

/// The ARIA grammar as static JSON — one call, zero runtime cost.
///
/// All fields are derived at startup from AriaLexiconLib's compile-time enum
/// definitions. The acceptance matrix is the full cross-product condensed to a
/// per-noun array of the verb strings that apply. The dashboard's Configuration
/// view renders these as an expandable ARIA Grammar panel.
///
/// LatticeLib metadata (FDC availability, data version, library version) is
/// included here because the Configuration view renders it alongside the lexicon
/// — one endpoint for all static capability/grammar data keeps the dashboard
/// load simple.
///
/// CONTENT-SAFETY INVARIANT: this payload contains only grammar vocabulary and
/// library version strings — never any estate or content data.
public struct LexiconPayload: Codable, Sendable, Equatable {
    /// All noun raw values from AriaLexiconLib.Noun.allCases (e.g. "drawer", "tunnel").
    public let nouns: [String]
    /// All verb raw values from AriaLexiconLib.Verb.allCases (e.g. "capture", "recall").
    public let verbs: [String]
    /// All adjective raw values from AriaLexiconLib.Adjective.allCases.
    public let adjectives: [String]
    /// Per-noun acceptance: maps each noun raw value to the set of verb raw values
    /// that Acceptance.verbs(for:) returns. Empty array for nouns that accept nothing
    /// (e.g. "vector" — substrate-managed, not directly verb-addressable).
    public let acceptance: [String: [String]]
    /// Whether the FDC (Frame Decimal Classification) index is loaded and available.
    /// Sourced from LatticeLib.FDC.isAvailable.
    public let fdcAvailable: Bool
    /// The FDC data version string (e.g. "2024.1"). Sourced from LatticeLib.FDC.dataVersion.
    public let fdcDataVersion: String
    /// The LatticeLib library version string. Sourced from LatticeLib.version.
    public let latticeVersion: String

    public init(
        nouns: [String],
        verbs: [String],
        adjectives: [String],
        acceptance: [String: [String]],
        fdcAvailable: Bool,
        fdcDataVersion: String,
        latticeVersion: String
    ) {
        self.nouns = nouns
        self.verbs = verbs
        self.adjectives = adjectives
        self.acceptance = acceptance
        self.fdcAvailable = fdcAvailable
        self.fdcDataVersion = fdcDataVersion
        self.latticeVersion = latticeVersion
    }
}
