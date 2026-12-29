// PostgreSQLBindValuesTests.swift
//
// The PostgreSQL fingerprint, array and JSON binds (PERSISTENCEKIT_SPEC B-21)
// against the shared fixture Tests/Conformance/postgres_bind_values.tsv.
// Every row binds the same bytes and the same JSON text.
// These are unit cases at the bind seam; they need no server.

@testable import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing

@Suite("PostgreSQL fingerprint, array and JSON binds: shared fixture")
struct PostgreSQLBindValuesTests {

    private struct FixtureRow { let kind: String; let label: String; let input: String; let expected: String }

    private static func fixtureRows() throws -> [FixtureRow] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/postgres_bind_values.tsv")
            .standardizedFileURL
        let text = try String(contentsOf: url, encoding: .utf8)
        return try text.split(separator: "\n").compactMap { line in
            guard !line.hasPrefix("#"), !line.isEmpty else { return nil }
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            try #require(f.count == 4, "fixture row has four fields: \(line)")
            return FixtureRow(kind: f[0], label: f[1], input: f[2], expected: f[3])
        }
    }

    /// Decode the fixture's %XX escapes into UTF-8 text.
    private static func percentDecoded(_ s: String) throws -> String {
        var bytes: [UInt8] = []
        var utf8 = Array(s.utf8)[...]
        while let b = utf8.popFirst() {
            if b == UInt8(ascii: "%") {
                let hex = String(decoding: utf8.prefix(2), as: UTF8.self)
                bytes.append(try #require(UInt8(hex, radix: 16), "bad escape in \(s)"))
                utf8 = utf8.dropFirst(2)
            } else {
                bytes.append(b)
            }
        }
        return try #require(String(bytes: bytes, encoding: .utf8))
    }

    private static func hexBytes(_ s: String) throws -> Data {
        var data = Data()
        var rest = Substring(s)
        while !rest.isEmpty {
            data.append(try #require(UInt8(rest.prefix(2), radix: 16)))
            rest = rest.dropFirst(2)
        }
        return data
    }

    private static func fingerprint(_ s: String) throws -> Fingerprint256 {
        let b = try s.split(separator: ".").map { try #require(UInt64($0, radix: 16)) }
        try #require(b.count == 4)
        return Fingerprint256(block0: b[0], block1: b[1], block2: b[2], block3: b[3])
    }

    private static func element(_ item: Substring) throws -> TypedValue {
        let colon = try #require(item.firstIndex(of: ":"), "element is type:value: \(item)")
        let type = item[..<colon]
        let value = String(item[item.index(after: colon)...])
        switch type {
        case "null": return .null
        case "bool": return .bool(value == "true")
        case "int": return .int(try #require(Int64(value)))
        case "bitmap": return .bitmap(try #require(Int64(value)))
        case "float": return .float(Double(bitPattern: try #require(UInt64(value, radix: 16))))
        case "text": return .text(try percentDecoded(value))
        case "uuid": return .uuid(try #require(UUID(uuidString: value)))
        case "timestamp":
            return .timestamp(Date(timeIntervalSince1970: Double(try #require(Int64(value))) / 1000))
        case "blob": return .blob(try hexBytes(value))
        case "json": return .json(Data(try percentDecoded(value).utf8))
        case "hlc":
            let p = try value.split(separator: ".").map { try #require(Int64($0)) }
            return .hlc(HLC(physicalTime: p[0], logicalCount: Int32(p[1]), nodeID: Int32(p[2])))
        case "fingerprint": return .fingerprint(try fingerprint(value))
        case "array": return .array([])
        default:
            Issue.record("unknown element type \(type)")
            return .null
        }
    }

    @Test func arrayBindsAsTheFixtureJSONText() throws {
        let rows = try Self.fixtureRows().filter { $0.kind == "array" }
        #expect(rows.count == 14)
        for row in rows {
            let elements = row.input == "-"
                ? []
                : try row.input.split(separator: ",").map(Self.element)
            #expect(postgresArrayJSONText(elements) == (try Self.percentDecoded(row.expected)), "\(row.label)")
        }
    }

    @Test func fingerprintBindsAsTheFixtureBytes() throws {
        let rows = try Self.fixtureRows().filter { $0.kind == "fingerprint" }
        #expect(rows.count == 4)
        for row in rows {
            #expect(postgresFingerprintBytes(try Self.fingerprint(row.input)) == (try Self.hexBytes(row.expected)),
                    "\(row.label)")
        }
    }

    @Test func jsonBindsAsTheFixtureBytes() throws {
        let rows = try Self.fixtureRows().filter { $0.kind == "json" }
        #expect(rows.count == 5)
        for row in rows {
            let input = try Self.hexBytes(row.input)
            if row.expected == "error" {
                #expect(throws: StorageError.self, "\(row.label)") { try PostgresJSONB(input) }
            } else {
                #expect(try PostgresJSONB(input).wireBytes == (try Self.hexBytes(row.expected)), "\(row.label)")
            }
        }
    }
}
