import FactExtractionKit

extension ReceivedJSON {
    /// Rules 1 to 6 in one pass, or nil when the bytes keep them. Strings are
    /// scanned whole, so their contents never count as structure or for the
    /// comma rule. Containers nested deeper than
    /// `FactJSONKeys.maximumNesting` (64) are refused: `JSONDecoder` reads
    /// deeper, and no received document nests more than a few levels. Malformed
    /// text that passes is the decoder's to refuse. Linear in the byte count:
    /// each byte is read a bounded number of times, and per-container and
    /// per-value work is bounded by the document's position count.
    static func structuralRefusal(_ bytes: [UInt8], positions: [Position]) -> String? {
        if bytes.starts(with: [0xEF, 0xBB, 0xBF]) { return "starts with a byte-order mark" }
        // A raw control byte is refused anywhere: JSON allows none inside a
        // string, and outside one it marks UTF-16 or UTF-32 text.
        if bytes.contains(where: { $0 < 0x20 && $0 != 0x09 && $0 != 0x0A && $0 != 0x0D }) {
            return "holds a control byte (not UTF-8 JSON text)"
        }
        var stack: [Container] = []
        // `expectingValue` is set after `:` in an object and after `[` or `,`
        // in an array: the next token is the value at the top container's
        // current key or index.
        var expectingKey = false, expectingValue = false, afterComma = false
        var index = 0
        while index < bytes.count {
            switch bytes[index] {
            case UInt8(ascii: "\""):
                guard let string = scanString(bytes, from: index) else { return "holds a bad escape" }
                if expectingKey, let top = stack.indices.last, stack[top].isObject {
                    if string.hasConfusable { return "names a key holding U+212A, U+037E or U+1FEF" }
                    // A key's text matters only in a dictionary (the ASCII
                    // rule) or on the way to a position (the path).
                    if string.end < bytes.count, stack[top].isDictionary || !stack[top].live.isEmpty {
                        guard let key = decodedKey(bytes[index...string.end]) else { return "names a key it cannot decode" }
                        if stack[top].isDictionary, !string.isASCII { return "names a non-ASCII key in a dictionary" }
                        stack[top].key = key
                    }
                } else if expectingValue {
                    expectingValue = false
                    switch valueKind(stack, positions) {
                    case .identifier where !string.isASCII: return "holds a non-ASCII identifier"
                    case .integer: return "holds a string where an integer is declared"
                    case .number: return "holds a string where a number is declared"
                    default: break
                    }
                }
                index = string.end
                afterComma = false
            case UInt8(ascii: "{"), UInt8(ascii: "["):
                // `expectingValue` is reset below, for this container's own slots.
                if expectingValue {
                    if let kind = valueKind(stack, positions), kind != .dictionary {
                        return "holds a container where an identifier, an integer, text or a number is declared"
                    }
                }
                let isObject = bytes[index] == UInt8(ascii: "{")
                // This container's path has `depth` steps; its last step is
                // the parent's current key or index.
                let depth = stack.count
                guard depth < FactJSONKeys.maximumNesting else { return "nests deeper than \(FactJSONKeys.maximumNesting) levels" }
                let live: [Int]
                if let parent = stack.last {
                    let step = parent.isObject ? Step.key(parent.key) : Step.index(parent.index)
                    live = parent.live.filter { matches(positions[$0].steps[depth - 1], step) }
                } else {
                    live = Array(positions.indices)
                }
                stack.append(Container(isObject: isObject,
                    isDictionary: isObject && live.contains { positions[$0].kind == .dictionary && positions[$0].steps.count == depth },
                    live: live.filter { positions[$0].steps.count > depth }))
                expectingKey = isObject
                expectingValue = !isObject
                afterComma = false
            case UInt8(ascii: "}"), UInt8(ascii: "]"):
                if afterComma { return "has a comma before a closing bracket" }
                _ = stack.popLast()
                expectingKey = false
                expectingValue = false
            case UInt8(ascii: ","):
                afterComma = true
                if let top = stack.indices.last {
                    if stack[top].isObject {
                        expectingKey = true
                    } else {
                        stack[top].index += 1
                        expectingValue = true
                    }
                }
            case UInt8(ascii: ":"):
                expectingKey = false
                expectingValue = stack.last?.isObject == true
                afterComma = false
            case 0x20, 0x09, 0x0A, 0x0D: break
            default:
                // A literal or a number starts here, or continues.
                if expectingValue {
                    expectingValue = false
                    switch valueKind(stack, positions) {
                    case .identifier: return "holds a non-string where an identifier is declared"
                    case .integer where !isIntegerLiteral(bytes, from: index):
                        return "holds a non-integer where an integer is declared"
                    // `true`, `false` and `null` start with a letter; a number
                    // starts with a minus or a digit (its grammar is the
                    // decoder's to check).
                    case .text: return "holds a non-string where text is declared"
                    case .number where !(bytes[index] == UInt8(ascii: "-")
                                         || (UInt8(ascii: "0")...UInt8(ascii: "9")).contains(bytes[index])):
                        return "holds a non-number where a number is declared"
                    default: break
                    }
                }
                expectingKey = false
                afterComma = false
            }
            index += 1
        }
        return nil
    }

    /// The kind of the value slot at the top container's current key or
    /// index, when a listed identifier, integer, text or number position
    /// names it (a dictionary position is checked when its object opens).
    private static func valueKind(_ stack: [Container], _ positions: [Position]) -> Kind? {
        guard let top = stack.last, !top.live.isEmpty else { return nil }
        // The value's path has `stack.count` steps; its last step is index
        // `stack.count - 1`.
        let last = stack.count - 1
        let step = top.isObject ? Step.key(top.key) : Step.index(top.index)
        return top.live.lazy.map { positions[$0] }
            .first { $0.kind != .dictionary && $0.steps.count == last + 1 && matches($0.steps[last], step) }?.kind
    }
}
