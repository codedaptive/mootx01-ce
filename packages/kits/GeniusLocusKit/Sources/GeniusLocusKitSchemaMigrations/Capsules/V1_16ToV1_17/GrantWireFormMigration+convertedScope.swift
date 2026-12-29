#if GLK_MIGRATION_V1_16_TO_V1_17
import Foundation
import GeniusLocusKit
import PersistenceKit

extension GrantWireFormMigration {
    /// The new-form `scope_json` for `text`: `text` itself when it already is
    /// the new form, the conversion of a legacy Swift form, or `nil`.
    package static func convertedScope(_ text: String) -> String? {
        let data = Data(text.utf8)
        if (try? GrantWireForm.scope(fromColumn: text)) != nil { return text }
        guard let legacy = try? JSONDecoder().decode(LegacySwiftScope.self, from: data) else { return nil }
        return GrantWireForm.json(legacy.scope)
    }
}

/// The pre-1.17 Swift `scope_json`. Mirrors the synthesized `Codable` of the
/// pre-1.17 `GrantScope`, re-declared on a mirror enum so legacy bytes decode
/// exactly.
private enum LegacySwiftScopeCases: Decodable {
    case wholeEstate
    case wing(String)
    case room(String)
    case latticeSubtree(udcCode: String)
    case singleRow(UUID)
}

private struct LegacySwiftScope: Decodable {
    let scope: GrantScope
    init(from decoder: any Decoder) throws {
        switch try LegacySwiftScopeCases(from: decoder) {
        case .wholeEstate: scope = .wholeEstate
        case .wing(let name): scope = .wing(name)
        case .room(let name): scope = .room(name)
        case .latticeSubtree(let code): scope = .latticeSubtree(udcCode: code)
        case .singleRow(let id): scope = .singleRow(id)
        }
    }
}
#endif
