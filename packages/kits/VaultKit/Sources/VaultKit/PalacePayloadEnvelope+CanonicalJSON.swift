import Foundation

extension PalacePayloadEnvelope {
    // MARK: - Canonical JSON

    /// Encode the payload as canonical JSON: sorted keys, no slash escaping —
    /// the same conventions as `CorpusDocument.canonicalJSON` and the Rust
    /// `serde_json` default, so both ports emit byte-identical envelopes.
    static func canonicalJSON(_ payload: PalaceEnvelopePayload) throws -> String {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        let data = try encoder.encode(payload)
        return String(decoding: data, as: UTF8.self)
    }

    /// Encode a per-noun envelope-field map as canonical JSON: sorted keys, no
    /// slash escaping — the same conventions as ``canonicalJSON(_:)`` and the
    /// Rust `serde_json` default, so both ports emit byte-identical four-noun
    /// envelopes for the same field map.
    static func canonicalFieldsJSON(_ fields: [String: PalaceJSONValue]) throws -> String {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        let data = try encoder.encode(fields)
        return String(decoding: data, as: UTF8.self)
    }
}
