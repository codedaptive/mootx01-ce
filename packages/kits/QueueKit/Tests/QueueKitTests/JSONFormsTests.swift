// JSONFormsTests.swift
//
// QUEUEKIT_SPEC C-9: how a job or signal file's JSON is read (duplicate keys,
// NaN and Infinity, integers beyond Int64, lone surrogates, nesting, trailing
// commas, byte-order marks and UTF-16, numbers written with a fraction or
// exponent). The cases are the shared fixture Fixtures/json_forms.tsv.

import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit

@Suite("Shared JSON forms (QUEUEKIT_SPEC C-9)")
struct JSONFormsTests {

    struct Row {
        let name: String; let target: String; let text: String; let expected: String
        /// The file's bytes: `text` with "{BOM}" as U+FEFF, encoded as UTF-16
        /// when it begins "{UTF16LE}" / "{UTF16BE}", else as UTF-8.
        var data: Data { JSONFormsTests.bytes(text) }
    }

    static func bytes(_ text: String) -> Data {
        let t = text.replacingOccurrences(of: "{BOM}", with: "\u{FEFF}")
        if t.hasPrefix("{UTF16LE}") { return String(t.dropFirst(9)).data(using: .utf16LittleEndian)! }
        if t.hasPrefix("{UTF16BE}") { return String(t.dropFirst(9)).data(using: .utf16BigEndian)! }
        return Data(t.utf8)
    }

    /// "{NEST:N}" stands for N "[" then N "]"; "{ZEROS:N}" for N "0".
    static func expandNest(_ s: String) -> String {
        var out = s
        while let open = out.range(of: "{ZEROS:") {
            let close = out.range(of: "}", range: open.upperBound..<out.endIndex)!
            let n = Int(out[open.upperBound..<close.lowerBound])!
            out.replaceSubrange(open.lowerBound..<close.upperBound, with: String(repeating: "0", count: n))
        }
        while let open = out.range(of: "{NEST:") {
            let close = out.range(of: "}", range: open.upperBound..<out.endIndex)!
            let n = Int(out[open.upperBound..<close.lowerBound])!
            out.replaceSubrange(open.lowerBound..<close.upperBound,
                                with: String(repeating: "[", count: n) + String(repeating: "]", count: n))
        }
        return out
    }

    static func rows() throws -> [Row] {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("Fixtures/json_forms.tsv")
        var base: [String: String] = [:]
        var out: [Row] = []
        for line in try String(contentsOf: url, encoding: .utf8).split(separator: "\n")
        where !line.hasPrefix("#") {
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            precondition(f.count == 5, "fixture row needs 5 fields: \(f[0])")
            let text: String
            if f[2] == "-" {
                text = f[3]
                base[f[1]] = text
            } else {
                let b = base[f[1]]!
                precondition(b.components(separatedBy: f[2]).count == 2, "replace text once: \(f[0])")
                text = b.replacingOccurrences(of: f[2], with: Self.expandNest(f[3]))
            }
            out.append(Row(name: f[0], target: f[1], text: text, expected: Self.expandNest(f[4])))
        }
        return out
    }

    static func hex(_ d: Data) -> String { d.map { String(format: "%02x", $0) }.joined() }

    /// What the file reads as for `field`, or nil when the field is not one
    /// of this target's.
    static func reading(_ row: Row, field: String) throws -> String? {
        let data = row.data
        if row.target == "signal" {
            let s = try WireFormat.decoder.decode(SignalFile.self, from: data)
            switch field {
            case "job_id": return s.jobID.rawValue
            case "status": return s.status.rawValue
            case "node_id": return String(s.completedAt.nodeID)
            case "physical_time": return String(s.completedAt.physicalTime)
            case "artifacts":
                return s.artifacts.map { a -> String in
                    switch a {
                    case .filePath(let v): return "file_path:\(v)"
                    case .commitHash(let v): return "commit_hash:\(v)"
                    case .signalFile(let v): return "signal_file:\(v)"
                    case .trajectoryStepID(let v): return "trajectory_step_id:\(v)"
                    }
                }.joined(separator: ",")
            default: return nil
            }
        }
        let j = try WireFormat.decoder.decode(Job.self, from: data)
        switch field {
        case "stream_id": return j.streamID.rawValue
        case "id": return j.id.rawValue
        case "priority": return String(j.priority)
        case "node_id": return String(j.submittedAt.nodeID)
        case "physical_time": return String(j.submittedAt.physicalTime)
        case "payload": return hex(j.payload)
        default: return nil
        }
    }

    @Test func everyRowReadsAsTheFixtureSays() throws {
        let rows = try Self.rows()
        #expect(rows.count == 128)
        // The encoding placeholders produce the bytes they name.
        let utf16 = try #require(rows.first { $0.name == "utf16le_bom" }).data
        #expect(Array(utf16.prefix(4)) == [0xFF, 0xFE, 0x7B, 0x00])
        #expect(Array(try #require(rows.first { $0.name == "utf16be" }).data.prefix(2)) == [0x00, 0x7B])
        #expect(Array(try #require(rows.first { $0.name == "utf8_bom" }).data.prefix(4)) == [0xEF, 0xBB, 0xBF, 0x7B])
        for row in rows {
            let data = row.data
            if row.expected == "REFUSED" {
                if row.target == "signal" {
                    #expect(throws: DecodingError.self, "case \(row.name)") {
                        _ = try WireFormat.decoder.decode(SignalFile.self, from: data)
                    }
                } else {
                    #expect(throws: DecodingError.self, "case \(row.name)") {
                        _ = try WireFormat.decoder.decode(Job.self, from: data)
                    }
                }
                continue
            }
            let eq = try #require(row.expected.firstIndex(of: "="), "case \(row.name)")
            let field = String(row.expected[..<eq])
            let value = String(row.expected[row.expected.index(after: eq)...])
            if field == "ext" {
                let job = try WireFormat.decoder.decode(Job.self, from: data)
                let want = try WireFormat.decoder.decode([String: CodableValue].self, from: Data(value.utf8))
                #expect(job.extensions == want, "case \(row.name)")
            } else if field.hasPrefix("ext.") {
                let job = try WireFormat.decoder.decode(Job.self, from: data)
                let key = String(field.dropFirst(4))
                let number = try #require(Double(value.replacingOccurrences(of: "float:", with: "")))
                #expect(job.extensions[key] == .double(number), "case \(row.name): \(String(describing: job.extensions[key]))")
            } else {
                let read = try Self.reading(row, field: field)
                #expect(read == value, "case \(row.name): read \(String(describing: read))")
            }
        }
    }

    /// The guard's boundary as a coding path: a value at path 100 reads and
    /// one at 101 is refused, without building the file from the fixture.
    @Test func extensionsNestingBoundary() throws {
        func file(_ n: Int) -> Data {
            let nest = String(repeating: "[", count: n) + String(repeating: "]", count: n)
            return Data((#"{"extensions":{"k":"# + nest + #"},"id":"j1","payload":"cA","priority":50,"stream_id":"s","submitted_at":{"logical_count":0,"node_id":1,"physical_time":1}}"#).utf8)
        }
        #expect(CodableValue.maxCodingPathLength == 100)
        _ = try WireFormat.decoder.decode(Job.self, from: file(99))
        #expect(throws: DecodingError.self) { _ = try WireFormat.decoder.decode(Job.self, from: file(100)) }
        #expect(throws: DecodingError.self) { _ = try WireFormat.decoder.decode(Job.self, from: file(511)) }
    }
}
