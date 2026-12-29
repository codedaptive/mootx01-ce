import Foundation

/// The granularity a grant exposes, per §6 scope axis.
///
/// `Codable` reads and writes the type-tagged wire form of the `scope_json`
/// column (`GrantWireForm`): `{"type":"wing","name":…}` and so on. The
/// conformance is written out in `GrantScope+WireForm.swift`, not synthesized.
public enum GrantScope: Sendable, Codable, Equatable {
    case wholeEstate
    case wing(String)
    case room(String)
    case latticeSubtree(udcCode: String)
    case singleRow(UUID)

    /// Deterministic token for the signing payload. The `scope_json` column
    /// holds the separate type-tagged wire form (`GrantWireForm`), so the
    /// column's form never changes what a signature covers.
    var signingToken: String {
        switch self {
        case .wholeEstate:                 return "estate"
        case .wing(let name):              return "wing:\(name)"
        case .room(let name):              return "room:\(name)"
        case .latticeSubtree(let code):    return "lattice:\(code)"
        case .singleRow(let id):           return "row:\(id.uuidString)"
        }
    }
}
