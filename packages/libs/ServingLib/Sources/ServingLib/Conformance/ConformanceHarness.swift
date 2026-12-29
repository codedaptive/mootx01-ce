import Foundation

public struct ConformanceHarness: Sendable {
    private let endpoint: URL
    private let transport: any ServingFrameTransport

    public init(endpoint: URL, transport: any ServingFrameTransport) {
        self.endpoint = endpoint
        self.transport = transport
    }

    public func run(folder: any ConformanceVectorFolder) async throws -> ConformanceReport {
        let cases = try folder.vectorFiles().sorted(by: { $0.key < $1.key }).flatMap { file, data in
            try ConformanceCase.decode(file: file, data: data)
        }
        guard !cases.isEmpty else { throw ConformanceHarnessError.noCases }
        var differing: [ConformanceDifference] = []
        for testCase in cases {
            if let difference = await check(testCase) {
                differing.append(difference)
            }
        }
        return ConformanceReport(casesRun: cases.count, differing: differing)
    }

    private func check(_ testCase: ConformanceCase) async -> ConformanceDifference? {
        let mismatch: (expected: String, actual: String)?
        do {
            let reply = try await transport.post(try testCase.request.frame(), to: endpoint)
            mismatch = firstMismatch(testCase, reply)
        } catch {
            mismatch = ("a reply", "transport error: \(error)")
        }
        return mismatch.map {
            ConformanceDifference(file: testCase.file, name: testCase.name, expected: $0.expected, actual: $0.actual)
        }
    }

    private func firstMismatch(_ testCase: ConformanceCase, _ reply: ServingHTTPReply) -> (expected: String, actual: String)? {
        if let status = testCase.expectedStatus, reply.status != status {
            return ("status \(status)", "status \(reply.status.map(String.init) ?? "none")")
        }
        let replyText = String(decoding: reply.body, as: UTF8.self)
        if let bytes = testCase.expectedBodyBytes, reply.body != Data(bytes.utf8) {
            return ("bodyBytes \(bytes)", "bodyBytes \(replyText)")
        }
        guard testCase.expectedBody != nil || !testCase.expectedFields.isEmpty else { return nil }
        guard let parsed = try? JSONValue.parse(reply.body) else {
            return ("a JSON body", "body \(replyText)")
        }
        if let body = testCase.expectedBody, parsed != body {
            return ("body \(jsonText(body))", "body \(jsonText(parsed))")
        }
        for path in testCase.expectedFields.keys.sorted() {
            let expected = testCase.expectedFields[path] ?? .null
            let actual = value(at: path, in: parsed)
            if actual != expected {
                return ("\(path) = \(jsonText(expected))", "\(path) = \(actual.map(jsonText) ?? "missing")")
            }
        }
        return nil
    }

    private func value(at path: String, in root: JSONValue) -> JSONValue? {
        path.split(separator: ".", omittingEmptySubsequences: false).reduce(Optional(root)) { current, segment in
            switch current {
            case .object(let object):
                return object[String(segment)]
            case .array(let array):
                guard let index = Int(segment), array.indices.contains(index) else { return nil }
                return array[index]
            default:
                return nil
            }
        }
    }

    private func jsonText(_ value: JSONValue) -> String {
        let data = try? JSONSerialization.data(
            withJSONObject: value.foundationObject,
            options: [.fragmentsAllowed, .sortedKeys, .withoutEscapingSlashes]
        )
        return data.map { String(decoding: $0, as: UTF8.self) } ?? String(describing: value)
    }
}
