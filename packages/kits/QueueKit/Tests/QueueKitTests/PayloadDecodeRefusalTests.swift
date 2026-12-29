// PayloadDecodeRefusalTests.swift
//
// QUEUEKIT_SPEC §6 (Decode), I-6: a job file whose "payload" string is not
// base64url is refused, never read as an empty payload. The cases are the
// shared fixture Fixtures/payload_base64url_cases.tsv.

import Testing
import Foundation
import SubstrateTypes
import QueueKitSharedTestSupport
@testable import QueueKit

@Suite("Job payload decode refusal (QUEUEKIT_SPEC §6, I-6)")
final class PayloadDecodeRefusalTests {

    /// One fixture row: `expected` is nil when the decode must be refused.
    struct Case { let name: String; let input: String; let expected: Data? }

    static func cases() throws -> [Case] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("Fixtures/payload_base64url_cases.tsv")
        let text = try String(contentsOf: url, encoding: .utf8)
        var out: [Case] = []
        for line in text.split(separator: "\n", omittingEmptySubsequences: true)
        where !line.hasPrefix("#") {
            let fields = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            precondition(fields.count == 3, "fixture row needs 3 fields: \(line)")
            let expected: Data?
            if fields[2] == "REFUSED" {
                expected = nil
            } else {
                var bytes = Data()
                var i = fields[2].startIndex
                while i < fields[2].endIndex {
                    let j = fields[2].index(i, offsetBy: 2)
                    bytes.append(UInt8(fields[2][i..<j], radix: 16)!)
                    i = j
                }
                expected = bytes
            }
            out.append(Case(name: fields[0], input: fields[1], expected: expected))
        }
        return out
    }

    /// A job file's bytes with `payload` set to `payload`, built through
    /// JSONSerialization from a valid encoding (never by text substitution).
    static func wire(payload: String, id: String = "j1", stream: String = "s") throws -> Data {
        let job = Job(
            id: JobID(rawValue: id), streamID: StreamID(rawValue: stream),
            submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1),
            payload: Data("p".utf8))
        var obj = try JSONSerialization.jsonObject(
            with: try WireFormat.encoder.encode(job)) as! [String: Any]
        obj["payload"] = payload
        return try JSONSerialization.data(withJSONObject: obj)
    }

    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit { try? FileManager.default.removeItem(at: root) }

    /// `Job.base64urlDecode` gives each fixture row's bytes, or nil for a
    /// refused row.
    @Test func base64urlDecodeMatchesTheSharedFixture() throws {
        let rows = try Self.cases()
        #expect(rows.count == 19)
        for row in rows {
            #expect(Job.base64urlDecode(row.input) == row.expected, "case \(row.name)")
        }
    }

    /// A job file whose payload is a refused row does not decode; an accepted
    /// row decodes to its bytes. Never an empty payload in place of a bad one.
    @Test func jobDecodeRefusesAnUndecodablePayload() throws {
        for row in try Self.cases() {
            let data = try Self.wire(payload: row.input)
            if let expected = row.expected {
                let job = try WireFormat.decoder.decode(Job.self, from: data)
                #expect(job.payload == expected, "case \(row.name)")
            } else {
                #expect(throws: DecodingError.self, "case \(row.name)") {
                    _ = try WireFormat.decoder.decode(Job.self, from: data)
                }
            }
        }
    }

    /// Replace the payload of the one job file in `new/` named for `id`.
    private func corruptPayload(of id: JobID, to payload: String) throws {
        let name = try #require(filesIn(root, "new").first { $0.contains(id.rawValue) })
        let path = root.appendingPathComponent("new").appendingPathComponent(name)
        try Self.wire(payload: payload, id: id.rawValue, stream: "s").write(to: path)
    }

    /// The all-streams drain claims the bad file, refuses it, and retires it
    /// to done/ (B-6). It is not handed out, and a second drain does not see it.
    @Test func drainRetiresABadPayloadJobAndNeverHandsItOut() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let good = Job(id: JobID(rawValue: "good"), streamID: StreamID(rawValue: "s"),
                       submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1), payload: Data("ok".utf8))
        let bad = Job(id: JobID(rawValue: "bad"), streamID: StreamID(rawValue: "s"),
                      submittedAt: HLC(physicalTime: 2, logicalCount: 0, nodeID: 1), payload: Data("x".utf8))
        try await fs.write(good)
        try await fs.write(bad)
        try corruptPayload(of: bad.id, to: "c$A")
        let first = try await fs.drainAvailable(limit: 100_000)
        #expect(first.map(\.job.id) == [good.id])
        #expect(filesIn(root, "done").contains { $0.contains("bad") })
        #expect(!filesIn(root, "cur").contains { $0.contains("bad") })
        let second = try await fs.drainAvailable(limit: 100_000)
        #expect(second.isEmpty)
    }

    /// The stream-scoped drain does the same for a bad file of its stream.
    @Test func streamDrainRetiresABadPayloadJobAndNeverHandsItOut() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let good = Job(id: JobID(rawValue: "good"), streamID: StreamID(rawValue: "s"),
                       submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1), payload: Data("ok".utf8))
        let bad = Job(id: JobID(rawValue: "bad"), streamID: StreamID(rawValue: "s"),
                      submittedAt: HLC(physicalTime: 2, logicalCount: 0, nodeID: 1), payload: Data("x".utf8))
        try await fs.write(good)
        try await fs.write(bad)
        try corruptPayload(of: bad.id, to: "cA=A")
        let first = try await fs.drainAvailable(stream: StreamID(rawValue: "s"), limit: 100_000)
        #expect(first.map(\.job.id) == [good.id])
        #expect(filesIn(root, "done").contains { $0.contains("bad") })
        #expect(!filesIn(root, "new").contains { $0.contains("bad") })
        let second = try await fs.drainAvailable(stream: StreamID(rawValue: "s"), limit: 100_000)
        #expect(second.isEmpty)
    }

    @Test func integerFieldReadsTheSharedNumberForms() throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("Fixtures/integer_field_number_forms.tsv")
        let rows = try String(contentsOf: url, encoding: .utf8)
            .split(separator: "\n").filter { !$0.hasPrefix("#") }
            .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
        #expect(rows.count == 37)
        for row in rows {
            #expect(row[2] == row[3], "case \(row[0])")
            #expect(row[2] == row[4], "case \(row[0])")
            var text = String(decoding: try Self.wire(payload: "cA"), as: UTF8.self)
            let range = try #require(text.range(of: "\"priority\":50"))
            text.replaceSubrange(range, with: "\"priority\":\(row[1])")
            let read = try? WireFormat.decoder.decode(Job.self, from: Data(text.utf8)).priority
            #expect(read.map(String.init) ?? "REFUSED" == row[2], "case \(row[0]): \(read.map(String.init) ?? "REFUSED")")
        }
    }
}
