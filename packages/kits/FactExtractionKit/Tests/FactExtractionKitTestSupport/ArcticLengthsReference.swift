import Foundation

public struct ArcticLengthsReference: Decodable, Equatable, Sendable {
    public struct Length: Decodable, Equatable, Sendable {
        public struct Span: Decodable, Equatable, Sendable {
            public let rowID: String
            public let spanIndex: Int
            public let text: String
            public let inputIDs: [Int32]
            public let probabilities: [Double]
            enum CodingKeys: String, CodingKey {
                case rowID = "row_id", spanIndex = "span_index", text, inputIDs = "input_ids", probabilities
            }
        }
        public let length: Int
        public let spans: [Span]
    }
    public let labels: [String]
    public let temperature: Double
    public let lengths: [Length]

    public init(contentsOf directory: URL) throws {
        self = try JSONDecoder().decode(Self.self, from: Data(contentsOf: directory.appendingPathComponent("reference.json")))
    }
}
