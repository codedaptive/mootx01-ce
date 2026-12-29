import FactExtractionKit
import ModelRuntimeKit

extension MootAIProtocol.Response {
    /// The Tiny extractor's answer to an `extraction` request: `result` as the
    /// response's `result` payload. Rust twin: `success`.
    ///
    /// - Throws: the encoder's error when `result` does not encode.
    static func success(requestID: UInt64, result: FactExtractionResponse) throws -> Self {
        Self(protocolVersion: MootAIProtocol.version, requestID: requestID, result: try MootAIPayload(encoding: result),
             rawOutput: nil, error: nil)
    }
}
