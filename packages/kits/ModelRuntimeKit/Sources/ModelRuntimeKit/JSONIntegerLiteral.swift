import Foundation

/// The strict JSON number rule: a value is an integer only when it was
/// written as an integer literal. `JSONDecoder` reads `2.0` into `Int`, so
/// this rule refuses it: `2` passes, `2.0`, `2e0`, `true`, a string, or a
/// value outside `Int64` do not.
/// It covers the models manifest, the install record, the judge manifest's
/// `schema_version` and `max_tokens`, and the standalone Arctic selector
/// manifest. The finder package and finder member manifests read an integral
/// float as its integer, by their own rule.
public enum JSONIntegerLiteral {
    /// The integer `value` holds when it is a JSON integer literal that fits
    /// `Int64`; nil otherwise. `value` is a `JSONSerialization` result.
    public static func int64(_ value: Any?) -> Int64? {
        // A literal past the integer types arrives as a decimal: out of range.
        guard let number = value as? NSNumber, !(number is NSDecimalNumber),
              CFGetTypeID(number) != CFBooleanGetTypeID() else { return nil }
        switch String(cString: number.objCType) {
        case "d", "f": return nil
        case "Q": return number.uint64Value <= UInt64(Int64.max) ? Int64(number.uint64Value) : nil
        default: return number.int64Value
        }
    }

    /// True unless one of `keys` at the top level of the JSON object in
    /// `data` is a number that is not an integer literal within `Int64`
    /// (`2.0`, `1e3`, a literal past the integer types). An absent key, or a
    /// value that is not a number, passes: the caller's decoder refuses those.
    public static func keysAreIntegerLiterals(_ data: Data, keys: [String]) -> Bool {
        guard let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else { return true }
        return keys.allSatisfy { key in
            guard let number = object[key] as? NSNumber, CFGetTypeID(number) != CFBooleanGetTypeID() else { return true }
            return int64(number) != nil
        }
    }
}
