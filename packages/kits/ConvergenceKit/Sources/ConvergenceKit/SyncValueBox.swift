// Over 150 lines: SyncValueBox, its private CodingKeys and its Codable extension must share one file.

import Foundation
import PersistenceKit
import SubstrateTypes

/// One TypedValue case, encoded with a discriminator.
///
/// JSON contract: adjacently-tagged encoding matching Rust's
/// `#[serde(tag = "kind", content = "payload")]`. The `kind` field
/// carries the type discriminator; `payload` carries the raw value.
/// For the `null` kind, `payload` is omitted (Rust serde omits
/// content for unit variants).
///
/// Timestamp payload is epoch seconds, written as an Int64 JSON integer. It
/// matches Rust's `SyncValueBox::Timestamp(i64)`. Rust's `TypedValue::Timestamp`
/// carries milliseconds, so it is not the same unit. Binary data (blob, json) is
/// encoded as a JSON array of UInt8, matching Rust's `Vec<u8>`
/// serde default.
public struct SyncValueBox: Sendable {
    public let kind: String
    public let payload: Payload

    public enum Payload: Sendable {
        case null
        case bool(Bool)
        case int(Int64)
        case bitmap(Int64)
        case float(Double)
        case text(String)
        case bytes(Data)
        case uuid(UUID)
        case timestamp(Date)
        case hlc(PackedHLC)
        case fingerprint(FingerprintWire)
        case array([SyncValueBox])
    }

    private enum CodingKeys: String, CodingKey {
        case kind
        case payload
    }

    public init(_ v: TypedValue) {
        switch v {
        case .null: self.kind = "null"; self.payload = .null
        case .bool(let b): self.kind = "bool"; self.payload = .bool(b)
        case .int(let i): self.kind = "int"; self.payload = .int(i)
        case .bitmap(let i): self.kind = "bitmap"; self.payload = .bitmap(i)
        case .float(let f): self.kind = "float"; self.payload = .float(f)
        case .text(let s): self.kind = "text"; self.payload = .text(s)
        case .blob(let d): self.kind = "blob"; self.payload = .bytes(d)
        case .uuid(let u): self.kind = "uuid"; self.payload = .uuid(u)
        case .timestamp(let d): self.kind = "timestamp"; self.payload = .timestamp(d)
        case .json(let d): self.kind = "json"; self.payload = .bytes(d)
        case .hlc(let h): self.kind = "hlc"; self.payload = .hlc(PackedHLC(h))
        case .fingerprint(let f): self.kind = "fingerprint"; self.payload = .fingerprint(FingerprintWire(f))
        case .array(let arr): self.kind = "array"; self.payload = .array(arr.map { SyncValueBox($0) })
        }
    }

    public var asTypedValue: TypedValue {
        switch payload {
        case .null: return .null
        case .bool(let b): return .bool(b)
        case .int(let i):
            return kind == "bitmap" ? .bitmap(i) : .int(i)
        case .bitmap(let i): return .bitmap(i)
        case .float(let f): return .float(f)
        case .text(let s): return .text(s)
        case .bytes(let d):
            return kind == "json" ? .json(d) : .blob(d)
        case .uuid(let u): return .uuid(u)
        case .timestamp(let d): return .timestamp(d)
        case .hlc(let h): return .hlc(h.asHLC)
        case .fingerprint(let f): return .fingerprint(f.asFingerprint)
        case .array(let arr): return .array(arr.map { $0.asTypedValue })
        }
    }
}

extension SyncValueBox: Codable {

    /// Maximum nesting depth for `SyncValueBox.array` on both encode and decode.
    ///
    /// WHY 3: LocusKit's actual usage is ≤2 (an array-of-scalars inside an
    /// array-of-rows). 3 gives one level of headroom. Deeper nesting is either
    /// adversarial inbound data or a local bug — in both cases it should fail
    /// loudly (DecodingError / EncodingError) rather than exhaust the stack or
    /// ship a hostile payload downstream.
    static let syncValueBoxMaxArrayDepth = 3

    /// Returns the deepest array nesting level within `items`.
    ///
    /// Array([scalars]) → 1. Array([Array([scalars])]) → 2. Etc.
    /// Non-array elements contribute 0 and are ignored when computing the max.
    private static func arrayNestingDepth(of items: [SyncValueBox]) -> Int {
        let childMax = items.compactMap { item -> Int? in
            guard case .array(let inner) = item.payload else { return nil }
            return arrayNestingDepth(of: inner)
        }.max() ?? 0
        return 1 + childMax
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(kind, forKey: .kind)
        switch payload {
        case .null:
            // Rust serde omits content for unit variants; we do the same.
            break
        case .bool(let v):
            try container.encode(v, forKey: .payload)
        case .int(let v), .bitmap(let v):
            try container.encode(v, forKey: .payload)
        case .float(let v):
            try container.encode(v, forKey: .payload)
        case .text(let v):
            try container.encode(v, forKey: .payload)
        case .bytes(let d):
            // Encode as [UInt8] array matching Rust's Vec<u8> serde default.
            try container.encode(Array(d), forKey: .payload)
        case .uuid(let v):
            try container.encode(v, forKey: .payload)
        case .timestamp(let d):
            // The wire carries whole epoch seconds, truncated toward zero.
            // The inclusive ±2^53 band is shared with Rust and keeps every
            // accepted integer exactly representable in a Double. Check the
            // truncated value before narrowing so non-finite or oversized
            // Dates throw rather than trap in Int64(_:).
            let interval = d.timeIntervalSince1970.rounded(.towardZero)
            guard interval.isFinite, interval.magnitude <= 0x1p53 else {
                throw EncodingError.invalidValue(
                    interval,
                    EncodingError.Context(
                        codingPath: container.codingPath + [CodingKeys.payload],
                        debugDescription: "timestamp seconds out of range: \(interval)"
                    )
                )
            }
            try container.encode(Int64(interval), forKey: .payload)
        case .hlc(let v):
            try container.encode(v, forKey: .payload)
        case .fingerprint(let v):
            try container.encode(v, forKey: .payload)
        case .array(let v):
            // Depth cap: refuse to encode arrays nested deeper than the max.
            // A local bug that produces deep nesting should fail loudly at
            // encode rather than ship a payload that peers will reject on decode.
            let nestingDepth = Self.arrayNestingDepth(of: v)
            guard nestingDepth <= Self.syncValueBoxMaxArrayDepth else {
                throw EncodingError.invalidValue(
                    nestingDepth,
                    EncodingError.Context(
                        codingPath: container.codingPath + [CodingKeys.payload],
                        debugDescription:
                            "SyncValueBox array nesting depth \(nestingDepth) exceeds " +
                            "maximum \(Self.syncValueBoxMaxArrayDepth). " +
                            "LocusKit usage is ≤2; deeper nesting is adversarial or corrupt."
                    )
                )
            }
            try container.encode(v, forKey: .payload)
        }
    }

    public init(from decoder: Decoder) throws {
        try self.init(from: decoder, depth: 0)
    }

    /// Depth-tracked decode. Called recursively for nested arrays.
    ///
    /// `depth` is the number of enclosing `array` layers at the call site.
    /// When `depth` reaches `syncValueBoxMaxArrayDepth`, any further `array`
    /// element throws a DecodingError — the record is counted as a per-record
    /// conflict by the engine, never a crash or stack exhaustion.
    private init(from decoder: Decoder, depth: Int) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        kind = try container.decode(String.self, forKey: .kind)
        switch kind {
        case "null":
            payload = .null
        case "bool":
            payload = .bool(try container.decode(Bool.self, forKey: .payload))
        case "int":
            payload = .int(try container.decode(Int64.self, forKey: .payload))
        case "bitmap":
            payload = .bitmap(try container.decode(Int64.self, forKey: .payload))
        case "float":
            payload = .float(try container.decode(Double.self, forKey: .payload))
        case "text":
            payload = .text(try container.decode(String.self, forKey: .payload))
        case "blob", "json":
            let bytes = try container.decode([UInt8].self, forKey: .payload)
            payload = .bytes(Data(bytes))
        case "uuid":
            payload = .uuid(try container.decode(UUID.self, forKey: .payload))
        case "timestamp":
            // SyncWireJSON applies the exact number-text rule on the wire path
            // and rewrites accepted payloads to integer text before this read.
            // A direct JSONDecoder caller gets this Int64 read and ±2^53 check,
            // not the exact-text validation that requires the original bytes.
            let secs: Int64
            do {
                secs = try container.decode(Int64.self, forKey: .payload)
            } catch {
                // For direct decoder callers, classify a failed Int64 read.
                // Foundation can round some fractional literals to integers;
                // only the preceding wire scan can judge their exact text.
                // Double here never recovers a value for acceptance.
                guard let interval = try? container.decode(Double.self, forKey: .payload) else {
                    throw error
                }
                let message = interval.isFinite && interval.rounded(.towardZero) != interval
                    ? "timestamp seconds must be an integer"
                    : "timestamp seconds out of range"
                throw DecodingError.dataCorruptedError(
                    forKey: .payload, in: container, debugDescription: message
                )
            }
            let maximumSeconds: Int64 = 1 << 53
            guard secs >= -maximumSeconds, secs <= maximumSeconds else {
                throw DecodingError.dataCorruptedError(
                    forKey: .payload, in: container,
                    debugDescription: "timestamp seconds out of range: \(secs)"
                )
            }
            payload = .timestamp(Date(timeIntervalSince1970: TimeInterval(secs)))
        case "hlc":
            payload = .hlc(try container.decode(PackedHLC.self, forKey: .payload))
        case "fingerprint":
            payload = .fingerprint(try container.decode(FingerprintWire.self, forKey: .payload))
        case "array":
            // Depth cap: reject arrays nested deeper than syncValueBoxMaxArrayDepth.
            // depth is the number of array layers enclosing this node. If we decoded
            // this element we'd be at depth+1, so check depth >= max (not >).
            guard depth < Self.syncValueBoxMaxArrayDepth else {
                throw DecodingError.dataCorruptedError(
                    forKey: .payload, in: container,
                    debugDescription:
                        "SyncValueBox array nesting depth \(depth + 1) exceeds " +
                        "maximum \(Self.syncValueBoxMaxArrayDepth). " +
                        "LocusKit usage is ≤2; depth >\(Self.syncValueBoxMaxArrayDepth) " +
                        "is adversarial or corrupt input. Counted as per-record conflict."
                )
            }
            // Decode elements manually via superDecoder() so we can pass depth+1
            // to each child, tracking nesting without decoder.userInfo mutation.
            var arrayContainer = try container.nestedUnkeyedContainer(forKey: .payload)
            var elements: [SyncValueBox] = []
            while !arrayContainer.isAtEnd {
                let elementDecoder = try arrayContainer.superDecoder()
                elements.append(try SyncValueBox(from: elementDecoder, depth: depth + 1))
            }
            payload = .array(elements)
        default:
            throw DecodingError.dataCorruptedError(
                forKey: .kind, in: container,
                debugDescription: "unknown SyncValueBox kind: \(kind)"
            )
        }
    }
}
