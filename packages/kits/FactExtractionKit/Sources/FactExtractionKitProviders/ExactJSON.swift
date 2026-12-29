import ModelRuntimeKit

enum ExactJSON: Equatable {
    struct Member: Equatable {
        let key: [UInt8]
        let value: ExactJSON
    }

    case object([Member])
    case array([ExactJSON])
    case string([UInt8])
    case scalar([UInt8])

    static func parse(_ bytes: [UInt8]) throws -> ExactJSON {
        var reader = ExactJSONReader(bytes: bytes)
        let value = try reader.value()
        reader.skipSpace()
        guard reader.index == bytes.count else { throw RuntimeFailure.assetMismatch }
        return value
    }

    func member(_ name: String) -> ExactJSON? {
        guard case .object(let members) = self else { return nil }
        let key = Array(name.utf8)
        return members.first { $0.key == key }?.value
    }
}

private struct ExactJSONReader {
    static let space: Set<UInt8> = [0x20, 0x09, 0x0A, 0x0D]
    static let delimiters = space.union(",]}".utf8)
    static let numeric = Set("0123456789+-.eE".utf8)
    static let literals = ["true", "false", "null"].map { Array($0.utf8) }
    let bytes: [UInt8]
    var index = 0

    mutating func skipSpace() {
        while index < bytes.count, Self.space.contains(bytes[index]) { index += 1 }
    }

    mutating func value() throws -> ExactJSON {
        skipSpace()
        guard index < bytes.count else { throw RuntimeFailure.assetMismatch }
        switch bytes[index] {
        case UInt8(ascii: "{"): return .object(try members())
        case UInt8(ascii: "["): return .array(try elements())
        case UInt8(ascii: "\""): return .string(try string())
        default: return .scalar(try scalar())
        }
    }

    private mutating func members() throws -> [ExactJSON.Member] {
        var members: [ExactJSON.Member] = []
        guard !opensEmpty(UInt8(ascii: "}")) else { return members }
        repeat {
            skipSpace()
            guard index < bytes.count, bytes[index] == UInt8(ascii: "\"") else { throw RuntimeFailure.assetMismatch }
            let key = try string()
            skipSpace()
            guard index < bytes.count, bytes[index] == UInt8(ascii: ":") else { throw RuntimeFailure.assetMismatch }
            index += 1
            members.append(.init(key: key, value: try value()))
        } while try continues(UInt8(ascii: "}"))
        return members
    }

    private mutating func elements() throws -> [ExactJSON] {
        var elements: [ExactJSON] = []
        guard !opensEmpty(UInt8(ascii: "]")) else { return elements }
        repeat { elements.append(try value()) } while try continues(UInt8(ascii: "]"))
        return elements
    }

    private mutating func opensEmpty(_ closing: UInt8) -> Bool {
        index += 1
        skipSpace()
        guard index < bytes.count, bytes[index] == closing else { return false }
        index += 1
        return true
    }

    private mutating func continues(_ closing: UInt8) throws -> Bool {
        skipSpace()
        guard index < bytes.count else { throw RuntimeFailure.assetMismatch }
        index += 1
        if bytes[index - 1] == closing { return false }
        guard bytes[index - 1] == UInt8(ascii: ",") else { throw RuntimeFailure.assetMismatch }
        return true
    }

    private mutating func scalar() throws -> [UInt8] {
        let start = index
        while index < bytes.count, !Self.delimiters.contains(bytes[index]) { index += 1 }
        let token = Array(bytes[start..<index])
        guard Self.literals.contains(token) || (!token.isEmpty && token.allSatisfy(Self.numeric.contains)) else {
            throw RuntimeFailure.assetMismatch
        }
        return token
    }

    private mutating func string() throws -> [UInt8] {
        index += 1
        var out: [UInt8] = []
        while index < bytes.count {
            let byte = bytes[index]
            index += 1
            switch byte {
            case UInt8(ascii: "\""): return out
            case UInt8(ascii: "\\"): try escape(into: &out)
            case 0..<0x20: throw RuntimeFailure.assetMismatch
            default: out.append(byte)
            }
        }
        throw RuntimeFailure.assetMismatch
    }

    private mutating func escape(into out: inout [UInt8]) throws {
        guard index < bytes.count else { throw RuntimeFailure.assetMismatch }
        let code = bytes[index]
        index += 1
        let simple: [UInt8: UInt8] = [UInt8(ascii: "\""): 0x22, UInt8(ascii: "\\"): 0x5C, UInt8(ascii: "/"): 0x2F,
                                      UInt8(ascii: "b"): 0x08, UInt8(ascii: "f"): 0x0C, UInt8(ascii: "n"): 0x0A,
                                      UInt8(ascii: "r"): 0x0D, UInt8(ascii: "t"): 0x09]
        if let byte = simple[code] { out.append(byte); return }
        guard code == UInt8(ascii: "u") else { throw RuntimeFailure.assetMismatch }
        var value = UInt32(try hex4())
        if (0xD800..<0xDC00).contains(value) {
            guard index + 1 < bytes.count, bytes[index] == UInt8(ascii: "\\"), bytes[index + 1] == UInt8(ascii: "u") else {
                throw RuntimeFailure.assetMismatch
            }
            index += 2
            let low = UInt32(try hex4())
            guard (0xDC00..<0xE000).contains(low) else { throw RuntimeFailure.assetMismatch }
            value = 0x10000 + (value - 0xD800) << 10 + (low - 0xDC00)
        }
        guard let scalar = Unicode.Scalar(value) else { throw RuntimeFailure.assetMismatch }
        UTF8.encode(scalar) { out.append($0) }
    }

    private mutating func hex4() throws -> UInt16 {
        guard index + 4 <= bytes.count,
              let value = UInt16(String(decoding: bytes[index..<(index + 4)], as: UTF8.self), radix: 16) else {
            throw RuntimeFailure.assetMismatch
        }
        index += 4
        return value
    }
}
