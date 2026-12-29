import Foundation
import SubstrateTypes
import Testing

struct FingerprintStorageFixture {
    let fingerprint: Fingerprint256
    let bytes: Data
    let hex: String

    init() throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/postgres_bind_values.tsv").standardizedFileURL
        let text = try String(contentsOf: url, encoding: .utf8)
        let line = try #require(text.split(separator: "\n").first { $0.hasPrefix("fingerprint\tascending-bytes\t") })
        let fields = line.split(separator: "\t")
        try #require(fields.count == 4)
        let blocks = try fields[2].split(separator: ".").map { try #require(UInt64($0, radix: 16)) }
        try #require(blocks.count == 4)
        fingerprint = Fingerprint256(block0: blocks[0], block1: blocks[1], block2: blocks[2], block3: blocks[3])
        hex = String(fields[3])
        var rest = fields[3]
        var decoded = Data()
        while !rest.isEmpty {
            decoded.append(try #require(UInt8(rest.prefix(2), radix: 16)))
            rest = rest.dropFirst(2)
        }
        bytes = decoded
    }
}
