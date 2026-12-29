import Foundation

extension StrictJSONScan {
    /// Builds the value of a frame that `check` accepts. A repeated key replaces the value
    /// it had before, so the last value wins, as in serde_json (A4). A number that `Double`
    /// cannot read here is an underflow, because `check` has already refused every overflow;
    /// it reads as zero, which serde_json also gives (A2). A string is read by JSONDecoder as
    /// a one-element array, so escapes and surrogate pairs are decoded by Foundation.
    static func decode(_ data: Data) throws -> JSONValue {
        try check(data)
        let b = [UInt8](data)
        var i = 0

        func skipWhitespace() {
            while i < b.count, b[i] == 0x20 || b[i] == 0x09 || b[i] == 0x0A || b[i] == 0x0D {
                i += 1
            }
        }
        /// The string at `i`, which is its opening quote. `check` has proved it is closed.
        func readString() throws -> String {
            let start = i
            i += 1
            while b[i] != 0x22 {
                i += (b[i] == 0x5C ? 2 : 1)
            }
            i += 1
            var wrapped = Data([0x5B])
            wrapped.append(contentsOf: b[start..<i])
            wrapped.append(0x5D)
            guard let text = try JSONDecoder().decode([String].self, from: wrapped).first else {
                throw MCPError(description: "a string did not decode at byte \(start)")
            }
            return text
        }
        func readNumber() -> Double {
            let start = i
            // The bytes a JSON number can contain: digits, sign, point and exponent marker.
            func isNumberByte(_ c: UInt8) -> Bool {
                (0x30...0x39).contains(c) || c == 0x2B || c == 0x2D || c == 0x2E || c == 0x45 || c == 0x65
            }
            while i < b.count, isNumberByte(b[i]) {
                i += 1
            }
            return Double(String(decoding: b[start..<i], as: UTF8.self)) ?? 0
        }
        func readValue() throws -> JSONValue {
            skipWhitespace()
            switch b[i] {
            case 0x7B:  // {
                i += 1
                var members: [String: JSONValue] = [:]
                skipWhitespace()
                if b[i] == 0x7D {
                    i += 1
                    return .object(members)
                }
                while true {
                    skipWhitespace()
                    let key = try readString()
                    skipWhitespace()
                    i += 1  // the colon, which `check` has proved is there
                    members[key] = try readValue()
                    skipWhitespace()
                    if b[i] == 0x2C {
                        i += 1
                        continue
                    }
                    i += 1  // the closing brace
                    return .object(members)
                }
            case 0x5B:  // [
                i += 1
                var items: [JSONValue] = []
                skipWhitespace()
                if b[i] == 0x5D {
                    i += 1
                    return .array(items)
                }
                while true {
                    items.append(try readValue())
                    skipWhitespace()
                    if b[i] == 0x2C {
                        i += 1
                        continue
                    }
                    i += 1  // the closing bracket
                    return .array(items)
                }
            case 0x22:
                return .string(try readString())
            case 0x74:
                i += 4
                return .bool(true)
            case 0x66:
                i += 5
                return .bool(false)
            case 0x6E:
                i += 4
                return .null
            default:
                return .number(readNumber())
            }
        }
        return try readValue()
    }
}
