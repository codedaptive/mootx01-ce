import Foundation

/// A JSON value carried opaquely by the worker envelope: the payloads another
/// kit owns (`extraction`, `shapedPrompt`, `result`) cross the wire as this,
/// so the envelope needs none of that kit's types and the pipe carries the
/// same JSON value. Rust twin: `model_runtime_kit::protocol::MootAIPayload`.
public enum MootAIPayload: Equatable, Sendable {
    case null
    case bool(Bool)
    case integer(Int64)
    case double(Double)
    case string(String)
    case array([MootAIPayload])
    case object([String: MootAIPayload])

    /// `value`'s JSON, as a payload.
    ///
    /// - Throws: the encoder's error when `value` does not encode.
    public init<T: Encodable>(encoding value: T) throws {
        self = try JSONDecoder().decode(MootAIPayload.self, from: JSONEncoder().encode(value))
    }

    /// This payload decoded as `type`.
    ///
    /// - Throws: the decoder's error when the payload is not a `type`.
    public func decode<T: Decodable>(_ type: T.Type) throws -> T {
        try JSONDecoder().decode(type, from: JSONEncoder().encode(self))
    }
}
