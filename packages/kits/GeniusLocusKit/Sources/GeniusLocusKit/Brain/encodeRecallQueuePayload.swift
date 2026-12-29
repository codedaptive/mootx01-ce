import Foundation

/// Encode one recall-side queue payload as JSON with its keys sorted, so equal payloads give equal bytes.
func encodeRecallQueuePayload(_ payload: some Encodable) throws -> Data {
    let encoder = JSONEncoder()
    encoder.outputFormatting = .sortedKeys
    return try encoder.encode(payload)
}
