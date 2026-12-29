import Foundation

extension GrantWireForm {
    /// Read a `scope_json` column. Throws `GrantError.legacyWireForm` for a
    /// form written before estate format 1.17, and a `DecodingError` for text
    /// that is no grant scope at all.
    package static func scope(fromColumn text: String) throws -> GrantScope {
        do {
            return try JSONDecoder().decode(GrantScope.self, from: Data(text.utf8))
        } catch is LegacyForm {
            throw GrantError.legacyWireForm(column: "scope_json")
        }
    }

    /// Read a `lifetime_json` column; the refusals are those of
    /// `scope(fromColumn:)`, plus a `decayWindow` whose `seconds` is written as
    /// a non-integer literal (`hasNonIntegerSecondsLiteral`).
    package static func lifetime(fromColumn text: String) throws -> GrantLifetime {
        let data = Data(text.utf8)
        if hasNonIntegerSecondsLiteral(data) {
            throw DecodingError.dataCorrupted(.init(codingPath: [],
                debugDescription: "grant wire form: decayWindow seconds is not an integer literal"))
        }
        do {
            return try JSONDecoder().decode(GrantLifetime.self, from: data)
        } catch is LegacyForm {
            throw GrantError.legacyWireForm(column: "lifetime_json")
        }
    }

    /// Whether `data` is an object whose `seconds` member is a number written
    /// with a fraction or an exponent (`5.0`, `5e0`). `JSONDecoder` reads such
    /// a literal into an `Int` when its value is whole and serde's `i64` does
    /// not, so the column reader refuses it to keep one accept set across the
    /// ports. `JSONSerialization` parses those literals as floating-point
    /// numbers and integer literals as integers, which `CFNumberIsFloatType`
    /// tells apart.
    static func hasNonIntegerSecondsLiteral(_ data: Data) -> Bool {
        guard let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let seconds = object["seconds"] as? NSNumber else { return false }
        return CFNumberIsFloatType(seconds)
    }
}
