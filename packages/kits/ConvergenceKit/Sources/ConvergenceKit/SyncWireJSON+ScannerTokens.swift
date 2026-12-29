extension SyncWireJSON.Scanner {
    mutating func readLiteral(_ literal: String) throws {
        for byte in literal.utf8 { try require(byte) }
    }

    mutating func readString() throws -> String {
        try require(34)
        var decoded: [UInt8] = []
        while index < bytes.count {
            let byte = bytes[index]
            index += 1
            if byte == 34 { return String(decoding: decoded, as: UTF8.self) }
            guard byte >= 32 else { throw SyncWireJSON.invalidJSON() }
            if byte != 92 {
                decoded.append(byte)
                continue
            }
            guard index < bytes.count else { throw SyncWireJSON.invalidJSON() }
            let escape = bytes[index]
            index += 1
            switch escape {
            case 34, 47, 92: decoded.append(escape)
            case 98: decoded.append(8)
            case 102: decoded.append(12)
            case 110: decoded.append(10)
            case 114: decoded.append(13)
            case 116: decoded.append(9)
            case 117:
                var scalarValue = try readHexQuad()
                if scalarValue >= 0xD800, scalarValue <= 0xDBFF {
                    try require(92)
                    try require(117)
                    let low = try readHexQuad()
                    guard low >= 0xDC00, low <= 0xDFFF else { throw SyncWireJSON.invalidJSON() }
                    scalarValue = 0x10000 + (scalarValue - 0xD800) * 0x400 + low - 0xDC00
                }
                guard let scalar = UnicodeScalar(scalarValue) else { throw SyncWireJSON.invalidJSON() }
                decoded.append(contentsOf: String(scalar).utf8)
            default:
                throw SyncWireJSON.invalidJSON()
            }
        }
        throw SyncWireJSON.invalidJSON()
    }

    mutating func readHexQuad() throws -> UInt32 {
        var value: UInt32 = 0
        for _ in 0..<4 {
            guard index < bytes.count else { throw SyncWireJSON.invalidJSON() }
            let byte = bytes[index]
            index += 1
            let digit: UInt32
            switch byte {
            case 48...57: digit = UInt32(byte - 48)
            case 65...70: digit = UInt32(byte - 65) + 10
            case 97...102: digit = UInt32(byte - 97) + 10
            default: throw SyncWireJSON.invalidJSON()
            }
            value = value * 16 + digit
        }
        return value
    }

    mutating func skipWhitespace() {
        while index < bytes.count {
            switch bytes[index] {
            case 9, 10, 13, 32: index += 1
            default: return
            }
        }
    }

    mutating func take(_ byte: UInt8) -> Bool {
        guard index < bytes.count, bytes[index] == byte else { return false }
        index += 1
        return true
    }

    mutating func require(_ byte: UInt8) throws {
        guard take(byte) else { throw SyncWireJSON.invalidJSON() }
    }
}
