import Foundation

/// Extracts the last top-level decoded `error` member from an already validated object.
/// Removes only RFC 8259 whitespace outside strings, retaining every other value byte.
private func initializeErrorToken(_ reply: Data) -> String? {
    var compacted: [UInt8] = []
    compacted.reserveCapacity(reply.count)
    var inString = false
    var escaped = false
    var depth = 0
    var keyStart = 0
    var valueStart = 0
    var isErrorKey = false
    var lastError: Range<Int>?

    for byte in reply {
        if !inString && (byte == 0x20 || byte == 0x09 || byte == 0x0A || byte == 0x0D) {
            continue
        }
        let index = compacted.count
        compacted.append(byte)
        if inString {
            if escaped { escaped = false }
            else if byte == 0x5C { escaped = true }
            else if byte == 0x22 { inString = false }
            continue
        }
        switch byte {
        case 0x22: // "
            inString = true
        case 0x7B, 0x5B: // { or [
            depth += 1
            if depth == 1 { keyStart = index + 1 }
        case 0x3A where depth == 1: // top-level member colon
            let key = try? JSONDecoder().decode(String.self, from: Data(compacted[keyStart..<index]))
            isErrorKey = key == "error"
            valueStart = index + 1
        case 0x2C where depth == 1: // top-level member comma
            if isErrorKey { lastError = valueStart..<index }
            keyStart = index + 1
        case 0x7D, 0x5D: // } or ]
            if depth == 1 && isErrorKey { lastError = valueStart..<index }
            depth -= 1
        default:
            break
        }
    }
    guard let lastError else { return nil }
    return String(decoding: compacted[lastError], as: UTF8.self)
}

/// Reads the startup `initialize` reply with serde_json-strict JSON parsing. Returns nil
/// when it is an object with a `result` member and no `error` member; otherwise returns
/// the refusal reason, preserving the last error value's lexemes. Malformed JSON,
/// including trailing commas, fails the handshake.
func initializeFailure(_ reply: Data) -> String? {
    guard let object = (try? StrictJSONScan.decode(reply))?.objectValue else {
        return "reply is not a JSON object"
    }
    if let token = initializeErrorToken(reply) {
        return "error reply: \(token)"
    }
    if object["result"] == nil {
        return "reply has no result member"
    }
    return nil
}
