// Job.swift
//
// Job (QUEUEKIT_SPEC § 2; shape in QUEUEKIT_INTERFACE § 2). Job uses the
// snake_case JSON wire format (`WireFormat`, QUEUEKIT_INTERFACE § 2;
// byte-identical across ports, SPEC C-7).

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

public struct Job: Sendable, Codable, Identifiable, Hashable {
    public let id: JobID
    public let streamID: StreamID
    public let submittedAt: HLC
    public let priority: Int
    public let payload: Data
    public var extensions: [String: CodableValue]

    public init(
        id: JobID,
        streamID: StreamID,
        submittedAt: HLC,
        priority: Int = 50,
        payload: Data,
        extensions: [String: CodableValue] = [:]
    ) {
        self.id = id
        self.streamID = streamID
        self.submittedAt = submittedAt
        self.priority = priority
        self.payload = payload
        self.extensions = extensions
    }

    // MARK: - Wire format (QUEUEKIT_INTERFACE § 2 `WireFormat`)

    private enum CodingKeys: String, CodingKey {
        case id, stream_id, submitted_at, priority, payload, extensions
    }

    private enum HLCKeys: String, CodingKey {
        case physical_time, logical_count, node_id
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.id = JobID(rawValue: try c.decode(String.self, forKey: .id))
        self.streamID = StreamID(
            rawValue: try c.decode(String.self, forKey: .stream_id))
        let h = try c.nestedContainer(keyedBy: HLCKeys.self, forKey: .submitted_at)
        let phys = try WholeNumberField.decode(h, forKey: .physical_time, in: Int64.min...Int64.max, from: decoder)
        let logical = Int32(try WholeNumberField.decode(h, forKey: .logical_count, in: Int64(Int32.min)...Int64(Int32.max), from: decoder))
        let nodeUnsigned = UInt32(try WholeNumberField.decode(h, forKey: .node_id, in: 0...Int64(UInt32.max), from: decoder))
        self.submittedAt = HLC(
            physicalTime: phys,
            logicalCount: logical,
            nodeID: Int32(bitPattern: nodeUnsigned))
        self.priority = Int(try WholeNumberField.decode(c, forKey: .priority, in: Int64.min...Int64.max, from: decoder))
        let payloadB64 = try c.decode(String.self, forKey: .payload)
        // A payload that is not base64url is refused, never read as empty
        // (QUEUEKIT_SPEC I-6). The Filesystem drains catch the
        // throw and retire the file to done/ (B-6).
        guard let payload = Self.base64urlDecode(payloadB64) else {
            throw DecodingError.dataCorruptedError(
                forKey: .payload, in: c, debugDescription: "payload is not base64url")
        }
        self.payload = payload
        self.extensions = try c.decode(
            [String: CodableValue].self, forKey: .extensions)
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(id.rawValue, forKey: .id)
        try c.encode(streamID.rawValue, forKey: .stream_id)
        var h = c.nestedContainer(keyedBy: HLCKeys.self, forKey: .submitted_at)
        try h.encode(submittedAt.physicalTime, forKey: .physical_time)
        try h.encode(submittedAt.logicalCount, forKey: .logical_count)
        try h.encode(UInt32(bitPattern: submittedAt.nodeID), forKey: .node_id)
        try c.encode(priority, forKey: .priority)
        try c.encode(Self.base64urlEncode(payload), forKey: .payload)
        try c.encode(extensions, forKey: .extensions)
    }

    // MARK: - base64url (RFC 4648 §5), no padding

    public static func base64urlEncode(_ data: Data) -> String {
        let b64 = data.base64EncodedString()
        var out = b64
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
        while out.hasSuffix("=") { out.removeLast() }
        return out
    }

    /// Decode a base64url string (RFC 4648 §5), padding optional, or nil
    /// when it is not one (QUEUEKIT_SPEC I-6): a character outside the
    /// alphabet (the standard "+" and "/" are accepted too, with the same
    /// values as "-" and "_"), "=" anywhere but
    /// the end or beyond what completes the final 4-character group, or an
    /// unpadded length 1 more than a multiple of 4. Unused low bits of the
    /// last character are ignored. The shape is checked here because
    /// Foundation's `Data(base64Encoded:)` alone accepts "cA=A", "cA===" and
    /// "==". Pinned by Tests/QueueKitTests/Fixtures/payload_base64url_cases.tsv.
    public static func base64urlDecode(_ s: String) -> Data? {
        let bytes = Array(s.utf8)
        var body = bytes.count
        while body > 0 && bytes[body - 1] == UInt8(ascii: "=") { body -= 1 }
        let padding = bytes.count - body
        for b in bytes[..<body] {
            switch b {
            case UInt8(ascii: "A")...UInt8(ascii: "Z"), UInt8(ascii: "a")...UInt8(ascii: "z"),
                 UInt8(ascii: "0")...UInt8(ascii: "9"), UInt8(ascii: "-"), UInt8(ascii: "_"),
                 UInt8(ascii: "+"), UInt8(ascii: "/"):
                continue
            default:
                return nil
            }
        }
        // Remainder 1 cannot hold a whole byte; padding may only complete
        // the final group (2 after a remainder of 2, 1 after 3, none after 0).
        let remainder = body % 4
        guard remainder != 1, padding <= (4 - remainder) % 4 else { return nil }
        var b64 = s
            .replacingOccurrences(of: "-", with: "+")
            .replacingOccurrences(of: "_", with: "/")
        while b64.count % 4 != 0 { b64.append("=") }
        return Data(base64Encoded: b64)
    }
}
