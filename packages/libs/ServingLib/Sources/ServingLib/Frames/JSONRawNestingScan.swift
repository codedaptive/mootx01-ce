import Foundation

public enum JSONRawNestingScan {

    public static func requireAcceptedNesting(in data: Data) throws {
        var depth = 0
        var inString = false
        var escaped = false
        for byte in data {
            if inString {
                if escaped {
                    escaped = false
                } else if byte == 0x5C {
                    escaped = true
                } else if byte == 0x22 {
                    inString = false
                }
                continue
            }
            switch byte {
            case 0x22:
                inString = true
            case 0x5B, 0x7B:
                depth += 1
                if depth > JSONValue.deepestAcceptedNesting {
                    throw JSONValueError.nestingTooDeep(deepestAccepted: JSONValue.deepestAcceptedNesting)
                }
            case 0x5D, 0x7D:
                depth = max(depth - 1, 0)
            default:
                break
            }
        }
    }
}
