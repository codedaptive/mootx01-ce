import Foundation
import Testing
import ServingLib
import ServingLibTestSupport

private struct MemoryFolder: ConformanceVectorFolder {
    let files: [String: Data]
    func vectorFiles() throws -> [String: Data] { files }
}

private struct ServerDown: Error {}

private let folder = MemoryFolder(files: [
    "b_cases.json": Data(#"""
    {"format":"serving-conformance-v1","cases":[
      {"name":"ping-bytes","request":{"jsonrpc":"2.0","id":1,"method":"ping"},
       "expect":{"status":200,"bodyBytes":"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}"}},
      {"name":"echo-body","request":{"jsonrpc":"2.0","id":2,"method":"echo"},
       "expect":{"body":{"jsonrpc":"2.0","id":2,"result":{"value":"x"}}}},
      {"name":"answer-fields","request":{"jsonrpc":"2.0","id":3,"method":"answer"},
       "expect":{"status":200,"fields":{"result.answer":42,"result.items.1":"b"}}}
    ]}
    """#.utf8),
])

private func server(answer: Int) -> StandInFrameTransport {
    StandInFrameTransport { frame, _ in
        let id = try JSONValue.parse(frame).objectValue?["id"]
        let body = switch id {
        case .integer(1): #"{"jsonrpc":"2.0","id":1,"result":{}}"#
        case .integer(2): #"{"result":{"value":"x"},"id":2,"jsonrpc":"2.0"}"#
        default: #"{"jsonrpc":"2.0","id":3,"result":{"answer":\#(answer),"items":["a","b"]}}"#
        }
        return ServingHTTPReply(status: 200, body: Data(body.utf8))
    }
}

private func statusFolder(_ file: String, _ status: String) -> MemoryFolder {
    MemoryFolder(files: [file: Data("""
    {"format":"serving-conformance-v1","cases":[
      {"name":"status","request":{"jsonrpc":"2.0","id":1,"method":"ping"},"expect":{"status":\(status)}}
    ]}
    """.utf8)])
}

private func cases(_ json: String) -> MemoryFolder {
    MemoryFolder(files: ["cases.json": Data(json.utf8)])
}

@Suite("Conformance harness")
struct ConformanceHarnessTests {

    private let endpoint = URL(fileURLWithPath: "/").appending(path: "serve")

    @Test func runReportsNothingWhenEveryCaseMatches() async throws {
        let transport = server(answer: 42)
        let report = try await ConformanceHarness(endpoint: endpoint, transport: transport).run(folder: folder)
        #expect(report == ConformanceReport(casesRun: 3, differing: []))
        let ids = try await transport.postedFrames().map { try JSONValue.parse($0).objectValue?["id"] }
        #expect(ids == [.integer(1), .integer(2), .integer(3)])
    }

    @Test func runReportsExactlyTheCaseAnsweredWrong() async throws {
        let report = try await ConformanceHarness(endpoint: endpoint, transport: server(answer: 41)).run(folder: folder)
        #expect(report == ConformanceReport(casesRun: 3, differing: [ConformanceDifference(
            file: "b_cases.json", name: "answer-fields", expected: "result.answer = 42", actual: "result.answer = 41"
        )]))
    }

    @Test func runReportsATransportErrorAsADifference() async throws {
        let transport = StandInFrameTransport { _, _ in throw ServerDown() }
        let report = try await ConformanceHarness(endpoint: endpoint, transport: transport).run(folder: folder)
        #expect(report.casesRun == 3)
        #expect(report.differing.map(\.name) == ["ping-bytes", "echo-body", "answer-fields"])
        #expect(report.differing.allSatisfy { $0.expected == "a reply" && $0.actual.hasPrefix("transport error: ") })
    }

    @Test func runRefusesAFolderNotWhollyInTheFormat() async throws {
        let bCases = try #require(folder.files["b_cases.json"])
        let rows: [(name: String, folder: MemoryFolder, expected: ConformanceHarnessError)] = [
            ("other format", MemoryFolder(files: [
                "a_other.json": Data(#"{"format":"aria-loopback-host-v1","cases":[{"host":null,"loopback":true}]}"#.utf8)
            ]), .invalidCaseFile(file: "a_other.json", reason: "format is not serving-conformance-v1")),
            ("not JSON", MemoryFolder(files: [
                "notes.txt": Data("plain text".utf8)
            ]), .invalidCaseFile(file: "notes.txt", reason: "not JSON")),
            ("malformed JSON", MemoryFolder(files: [
                "c_broken.json": Data("{not json".utf8)
            ]), .invalidCaseFile(file: "c_broken.json", reason: "not JSON")),
            ("unknown expect key", MemoryFolder(files: [
                "d_keys.json": Data(#"""
                {"format":"serving-conformance-v1","cases":[
                  {"name":"unknown-key","request":{"jsonrpc":"2.0","id":1,"method":"ping"},
                   "expect":{"status":200,"body_bytes":"x"}}
                ]}
                """#.utf8)
            ]), .invalidCaseFile(file: "d_keys.json", reason: "case unknown-key has unknown expect key body_bytes")),
            ("empty folder", MemoryFolder(files: [:]), .noCases),
            ("folder with zero cases", MemoryFolder(files: [
                "e_none.json": Data(#"{"format":"serving-conformance-v1","cases":[]}"#.utf8)
            ]), .noCases),
            ("mixed", MemoryFolder(files: [
                "b_cases.json": bCases,
                "notes.txt": Data("plain text".utf8)
            ]), .invalidCaseFile(file: "notes.txt", reason: "not JSON")),
            ("status -1", statusFolder("f_minus.json", "-1"),
             .invalidCaseFile(file: "f_minus.json", reason: "case status status is not an HTTP status")),
            ("status 99", statusFolder("f_99.json", "99"),
             .invalidCaseFile(file: "f_99.json", reason: "case status status is not an HTTP status")),
            ("status 600", statusFolder("f_600.json", "600"),
             .invalidCaseFile(file: "f_600.json", reason: "case status status is not an HTTP status")),
            ("status 200.5", statusFolder("f_fraction.json", "200.5"),
             .invalidCaseFile(file: "f_fraction.json", reason: "case status status is not an HTTP status")),
            ("both request and requestBytes", MemoryFolder(files: [
                "g_both.json": Data(#"""
                {"format":"serving-conformance-v1","cases":[
                  {"name":"both","request":{"jsonrpc":"2.0","id":1,"method":"ping"},"requestBytes":"{}",
                   "expect":{"status":200}}
                ]}
                """#.utf8)
            ]), .invalidCaseFile(file: "g_both.json", reason: "case both has both request and requestBytes")),
            ("neither request nor requestBytes", MemoryFolder(files: [
                "g_neither.json": Data(#"{"format":"serving-conformance-v1","cases":[{"name":"neither","expect":{"status":200}}]}"#.utf8)
            ]), .invalidCaseFile(
                file: "g_neither.json", reason: "case 0 needs name, expect and one of request or requestBytes"
            )),
            ("no cases array", cases(#"{"format":"serving-conformance-v1"}"#),
             .invalidCaseFile(file: "cases.json", reason: "no cases array")),
            ("case without name", cases(#"{"format":"serving-conformance-v1","cases":[{"request":{},"expect":{}}]}"#),
             .invalidCaseFile(file: "cases.json", reason: "case 0 needs name, expect and one of request or requestBytes")),
            ("case without expect", cases(#"{"format":"serving-conformance-v1","cases":[{"name":"a","request":{}}]}"#),
             .invalidCaseFile(file: "cases.json", reason: "case 0 needs name, expect and one of request or requestBytes")),
            ("status not a number", cases(#"{"format":"serving-conformance-v1","cases":[{"name":"a","request":{},"expect":{"status":"200"}}]}"#),
             .invalidCaseFile(file: "cases.json", reason: "case a status is not an HTTP status")),
            ("bodyBytes not a string", cases(#"{"format":"serving-conformance-v1","cases":[{"name":"a","request":{},"expect":{"bodyBytes":7}}]}"#),
             .invalidCaseFile(file: "cases.json", reason: "case a bodyBytes is not a string")),
            ("fields not an object", cases(#"{"format":"serving-conformance-v1","cases":[{"name":"a","request":{},"expect":{"fields":[1]}}]}"#),
             .invalidCaseFile(file: "cases.json", reason: "case a fields is not an object")),
            ("requestBytes not a string", cases(#"{"format":"serving-conformance-v1","cases":[{"name":"a","requestBytes":7,"expect":{}}]}"#),
             .invalidCaseFile(file: "cases.json", reason: "case a requestBytes is not a string"))
        ]

        for row in rows {
            let transport = server(answer: 42)
            var caught: ConformanceHarnessError?
            do {
                _ = try await ConformanceHarness(endpoint: endpoint, transport: transport).run(folder: row.folder)
            } catch let error as ConformanceHarnessError {
                caught = error
            } catch {
                Issue.record("row \(row.name) threw \(error), not a ConformanceHarnessError")
            }
            #expect(caught == row.expected, "row \(row.name)")
            let frames = try await transport.postedFrames()
            #expect(frames.isEmpty, "row \(row.name) posts no frame")
        }
    }

    @Test func runComparesAStatusWrittenAsANumberAsItsInteger() async throws {
        let rows: [(written: String, replyStatus: Int, differing: [ConformanceDifference])] = [
            ("200.0", 200, []),
            ("2e2", 200, []),
            ("200.0", 201, [ConformanceDifference(file: "h.json", name: "status", expected: "status 200", actual: "status 201")]),
            ("2e2", 201, [ConformanceDifference(file: "h.json", name: "status", expected: "status 200", actual: "status 201")])
        ]
        for row in rows {
            let transport = StandInFrameTransport { _, _ in ServingHTTPReply(status: row.replyStatus, body: Data()) }
            let report = try await ConformanceHarness(endpoint: endpoint, transport: transport)
                .run(folder: statusFolder("h.json", row.written))
            #expect(report == ConformanceReport(casesRun: 1, differing: row.differing), "status \(row.written) reply \(row.replyStatus)")
        }
    }

    @Test func runPostsTheBytesOfARequestBytesCaseAsTheyAre() async throws {
        let text = #"{"jsonrpc": "2.0", "id": 9, "method": "#
        let file = Data(#"""
        {"format":"serving-conformance-v1","cases":[
          {"name":"truncated","requestBytes":"{\"jsonrpc\": \"2.0\", \"id\": 9, \"method\": ",
           "expect":{"status":200,"fields":{"error.code":-32700}}}
        ]}
        """#.utf8)
        let transport = StandInFrameTransport { _, _ in
            ServingHTTPReply(status: 200, body: Data(#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}"#.utf8))
        }
        let report = try await ConformanceHarness(endpoint: endpoint, transport: transport)
            .run(folder: MemoryFolder(files: ["i_bytes.json": file]))
        #expect(report == ConformanceReport(casesRun: 1, differing: []))
        #expect(await transport.postedFrames() == [Data(text.utf8)])
    }

    @Test func decodeReadsACaseWithItsExpectations() throws {
        let cases = try ConformanceCase.decode(file: "b_cases.json", data: try #require(folder.files["b_cases.json"]))
        #expect(cases.last == ConformanceCase(
            file: "b_cases.json", name: "answer-fields",
            request: .json(.object(["jsonrpc": .string("2.0"), "id": .integer(3), "method": .string("answer")])),
            expectedStatus: 200,
            expectedFields: ["result.answer": .integer(42), "result.items.1": .string("b")]
        ))
    }
}
