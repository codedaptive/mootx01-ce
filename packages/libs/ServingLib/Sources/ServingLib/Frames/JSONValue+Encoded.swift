import Foundation

extension JSONValue {
    public func encoded() throws -> Data {
        try drainingAutoreleasePool {
            var out = Data()
            try write(into: &out)
            return out
        }
    }

    private func write(into out: inout Data) throws {
        switch self {
        case .array(let values):
            out.append(UInt8(ascii: "["))
            for (index, value) in values.enumerated() {
                if index > 0 { out.append(UInt8(ascii: ",")) }
                try value.write(into: &out)
            }
            out.append(UInt8(ascii: "]"))
        case .object(let members):
            out.append(UInt8(ascii: "{"))
            let sorted = members.sorted { $0.key.utf8.lexicographicallyPrecedes($1.key.utf8) }
            for (index, member) in sorted.enumerated() {
                if index > 0 { out.append(UInt8(ascii: ",")) }
                try JSONValue.string(member.key).writeLeaf(into: &out)
                out.append(UInt8(ascii: ":"))
                try member.value.write(into: &out)
            }
            out.append(UInt8(ascii: "}"))
        case .null, .bool, .integer, .double, .string:
            try writeLeaf(into: &out)
        }
    }

    private func writeLeaf(into out: inout Data) throws {
        out.append(try JSONSerialization.data(
            withJSONObject: foundationObject,
            options: [.fragmentsAllowed, .withoutEscapingSlashes]
        ))
    }
}
