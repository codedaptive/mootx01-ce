import Foundation

extension JsonSeedFile {
    // MARK: Small helpers

    /// Every decode and validation rule in `parse` answers with the
    /// seed-file class, which the ARIA surface reports as the caller's
    /// argument problem. Path, byte-ceiling and lineage-collision failures
    /// in `importSeed` throw `.adapterError` directly and stay availability
    /// refusals.
    static func err(_ message: String) -> VaultKitError {
        .seedFileInvalid(message)
    }

    /// `facts` / `tunnels` are optional sections; when present they must be
    /// arrays (a non-array value is a schema violation, not an empty default).
    static func optionalArray(_ root: [String: Any], _ key: String) throws -> [Any] {
        guard let value = root[key] else { return [] }
        guard let array = value as? [Any] else {
            throw err("\(key) must be an array when present")
        }
        return array
    }

    /// Strict integer extraction: JSONSerialization surfaces numbers as
    /// NSNumber; a fractional value (1.5) must NOT truncate to a valid
    /// version, so the double round-trip is checked.
    static func intValue(_ value: Any) -> Int? {
        guard let number = value as? NSNumber else { return nil }
        // Reject booleans (NSNumber bridges true/false) and fractionals.
        if CFGetTypeID(number) == CFBooleanGetTypeID() { return nil }
        let int = number.intValue
        guard Double(int) == number.doubleValue else { return nil }
        return int
    }

    /// Render an unknown-value diagnostic: the string itself when the value
    /// is a string (the common case — a bad label), else its JSON type name.
    static func stringOrType(_ value: Any?) -> String {
        if let s = value as? String { return s }
        switch value {
        case is NSNumber: return "<number>"
        case is [Any]: return "<array>"
        case is [String: Any]: return "<object>"
        case nil, is NSNull: return "<null>"
        default: return "<unknown>"
        }
    }
}
