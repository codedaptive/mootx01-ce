import Foundation

func proxyRawIDLiteral(in frame: Data) -> String? {
    var scanner = RawMemberScanner(bytes: Array(frame))
    return scanner.lastIDLiteral()
}

private struct RawMemberScanner {
    let bytes: [UInt8]
    var index = 0

    mutating func lastIDLiteral() -> String? {
        skipWhitespace()
        guard take(UInt8(ascii: "{")) else { return nil }
        var found: String?
        while true {
            skipWhitespace()
            let keyStart = index
            guard peek == UInt8(ascii: "\""), skipString() else { return found }
            let isID = keyDecodesToID(bytes[keyStart..<index])
            skipWhitespace()
            guard take(UInt8(ascii: ":")) else { return found }
            skipWhitespace()
            let valueStart = index
            guard skipValue() else { return found }
            if isID { found = String(decoding: bytes[valueStart..<index], as: UTF8.self) }
            skipWhitespace()
            guard take(UInt8(ascii: ",")) else { return found }
        }
    }

    private var peek: UInt8? { index < bytes.count ? bytes[index] : nil }

    private mutating func take(_ byte: UInt8) -> Bool {
        guard peek == byte else { return false }
        index += 1
        return true
    }

    private mutating func skipWhitespace() {
        while let byte = peek, byte == 0x20 || byte == 0x09 || byte == 0x0A || byte == 0x0D { index += 1 }
    }

    private mutating func skipString() -> Bool {
        index += 1
        while let byte = peek {
            index += byte == UInt8(ascii: "\\") ? 2 : 1
            if byte == UInt8(ascii: "\"") { return true }
        }
        return false
    }

    private mutating func skipValue() -> Bool {
        switch peek {
        case UInt8(ascii: "\""): return skipString()
        case UInt8(ascii: "{"), UInt8(ascii: "["): return skipNested()
        case nil: return false
        default: return skipScalar()
        }
    }

    private mutating func skipNested() -> Bool {
        var depth = 0
        while let byte = peek {
            switch byte {
            case UInt8(ascii: "\""):
                guard skipString() else { return false }
                continue
            case UInt8(ascii: "{"), UInt8(ascii: "["):
                depth += 1
            case UInt8(ascii: "}"), UInt8(ascii: "]"):
                depth -= 1
            default:
                break
            }
            index += 1
            if depth == 0 { return true }
        }
        return false
    }

    private mutating func skipScalar() -> Bool {
        let start = index
        while let byte = peek, !",}] \t\r\n".utf8.contains(byte) { index += 1 }
        return index > start
    }

    private func keyDecodesToID(_ key: ArraySlice<UInt8>) -> Bool {
        if key.elementsEqual("\"id\"".utf8) { return true }
        guard key.contains(UInt8(ascii: "\\")) else { return false }
        return (try? JSONValue.parse(Data(key))) == .string("id")
    }
}
