import Foundation

public struct ConformanceCase: Sendable, Equatable {
    public static let format = "serving-conformance-v1"

    public let file: String
    public let name: String
    public let request: ConformanceRequest
    public let expectedStatus: Int?
    public let expectedBody: JSONValue?
    public let expectedBodyBytes: String?
    public let expectedFields: [String: JSONValue]

    public init(
        file: String,
        name: String,
        request: ConformanceRequest,
        expectedStatus: Int? = nil,
        expectedBody: JSONValue? = nil,
        expectedBodyBytes: String? = nil,
        expectedFields: [String: JSONValue] = [:]
    ) {
        self.file = file
        self.name = name
        self.request = request
        self.expectedStatus = expectedStatus
        self.expectedBody = expectedBody
        self.expectedBodyBytes = expectedBodyBytes
        self.expectedFields = expectedFields
    }

    private static let expectKeys: Set<String> = ["status", "body", "bodyBytes", "fields"]

    public static func decode(file: String, data: Data) throws -> [ConformanceCase] {
        let invalid = { (reason: String) in ConformanceHarnessError.invalidCaseFile(file: file, reason: reason) }
        let parsed: JSONValue
        do {
            parsed = try JSONValue.parse(data)
        } catch {
            throw invalid("not JSON")
        }
        guard let root = parsed.objectValue, root["format"]?.stringValue == format else {
            throw invalid("format is not serving-conformance-v1")
        }
        guard let cases = root["cases"]?.arrayValue else {
            throw invalid("no cases array")
        }
        return try cases.enumerated().map { index, value in
            try decodeCase(file: file, index: index, value: value, invalid: invalid)
        }
    }

    private static func decodeCase(
        file: String,
        index: Int,
        value: JSONValue,
        invalid: (String) -> ConformanceHarnessError
    ) throws -> ConformanceCase {
        guard let object = value.objectValue,
              let name = object["name"]?.stringValue,
              let expect = object["expect"]?.objectValue,
              object["request"] != nil || object["requestBytes"] != nil else {
            throw invalid("case \(index) needs name, expect and one of request or requestBytes")
        }
        let request = try decodeRequest(name: name, object: object, invalid: invalid)
        if let key = expect.keys.sorted().first(where: { !expectKeys.contains($0) }) {
            throw invalid("case \(name) has unknown expect key \(key)")
        }
        return ConformanceCase(
            file: file,
            name: name,
            request: request,
            expectedStatus: try expect["status"].map { status in
                guard let code = status.integerValue, (100...599).contains(code) else {
                    throw invalid("case \(name) status is not an HTTP status")
                }
                return Int(code)
            },
            expectedBody: expect["body"],
            expectedBodyBytes: try expect["bodyBytes"].map { bytes in
                guard let text = bytes.stringValue else { throw invalid("case \(name) bodyBytes is not a string") }
                return text
            },
            expectedFields: try expect["fields"].map { fields in
                guard let object = fields.objectValue else { throw invalid("case \(name) fields is not an object") }
                return object
            } ?? [:]
        )
    }

    private static func decodeRequest(
        name: String,
        object: [String: JSONValue],
        invalid: (String) -> ConformanceHarnessError
    ) throws -> ConformanceRequest {
        if let request = object["request"] {
            guard object["requestBytes"] == nil else { throw invalid("case \(name) has both request and requestBytes") }
            return .json(request)
        }
        guard let text = object["requestBytes"]?.stringValue else {
            throw invalid("case \(name) requestBytes is not a string")
        }
        return .bytes(text)
    }
}
