import Foundation

enum DescriptorWholeNumberPrepass {
    static func canonicalize(_ data: Data, descriptorAt root: [String]) throws -> Data {
        var scanner = Scanner(bytes: [UInt8](data))
        return try scanner.canonicalize(from: .ancestor(remaining: root[...]))
    }
}
