import Foundation

extension FirstPartyAuthProtocol {

    public static func strictJSONObject(
        _ data: Data, expected: Set<String>, maxBytes: Int = handshakeMaxBodyBytes
    ) -> [String: Any]? {
        guard data.count <= maxBytes else { return nil }
        guard (try? JSONUTF8Gate.requireUTF8(in: data)) != nil else { return nil }
        guard let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            return nil
        }
        guard Set(object.keys) == expected else { return nil }
        guard let keys = topLevelJSONKeys(data) else { return nil }
        guard keys.count == expected.count, Set(keys) == expected else { return nil }
        return object
    }

    public static func topLevelJSONKeys(_ data: Data) -> [String]? {
        var keys: [String] = []
        var depth = 0
        var pendingKey: String?
        var inString = false
        var escaped = false
        var current = [UInt8]()

        for byte in data {
            if inString {
                if escaped {
                    escaped = false
                    current.append(byte)
                } else if byte == 0x5C {
                    escaped = true
                    current.append(byte)
                } else if byte == 0x22 {
                    inString = false
                    if depth == 1 { pendingKey = String(decoding: current, as: UTF8.self) }
                    current.removeAll()
                } else {
                    current.append(byte)
                }
            } else {
                switch byte {
                case 0x22: inString = true
                case 0x7B, 0x5B: depth += 1; pendingKey = nil
                case 0x7D, 0x5D:
                    depth -= 1
                    pendingKey = nil
                    if depth < 0 { return nil }
                case 0x3A:
                    if depth == 1, let key = pendingKey { keys.append(key) }
                    pendingKey = nil
                case 0x2C: pendingKey = nil
                default: break
                }
            }
        }
        guard depth == 0, !inString else { return nil }
        return keys
    }

    public static func exactUInt64(_ value: Any?) -> UInt64? {
        guard let number = value as? NSNumber else { return nil }
        if CFGetTypeID(number) == CFBooleanGetTypeID() { return nil }
        return UInt64(number.stringValue)
    }
}
