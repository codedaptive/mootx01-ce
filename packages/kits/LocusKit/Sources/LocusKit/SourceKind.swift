import Foundation

/// What class of external source a `SourceCatalogEntry` records.
///
/// Stored as its raw `Int` so the column round-trips a stable integer,
/// and decoded with a fail-closed fallback to `.user` for unrecognised
/// raws — the same safe-baseline convention every operational enum in
/// LocusKit follows. The cases mirror `LearnedReferenceSource`
/// (`LearnedReferenceSource.swift`): the acquisition channel a
/// reference was learned through is the same vocabulary as the kind of
/// source it came from.
public enum SourceKind: Int, Equatable, Codable, Sendable, CaseIterable {
    /// A source the user supplied directly.
    case user = 0
    /// A federated peer estate.
    case federation = 1
    /// A source shared through household pairing.
    case householdPairing = 2
    /// A source shared through fleet pairing.
    case fleetPairing = 3
    /// A source inherited from a tier aggregator.
    case tierInheritance = 4
    /// A directly paired estate.
    case pairedEstate = 5

    /// Decode a stored raw with a fail-closed fallback to `.user` for
    /// unrecognised values, matching the operational-enum convention.
    public static func fromRaw(_ raw: Int) -> SourceKind {
        SourceKind(rawValue: raw) ?? .user
    }
}
