// CodableValue.swift
//
// The JSON value of a job's caller-defined extensions.

import Foundation

/// Caller-defined extensions blob. Strings, ints, doubles, booleans,
/// nulls, arrays, and nested objects survive a `send()`/`drain()`
/// round-trip per SPEC I-6, within the decode bound
/// (`maxCodingPathLength`), with one exception: `WireFormat.encoder` writes
/// an integral Double without a fraction (`.double(1.0)` as `1`, `-0.0` as
/// `-0`), so it reads back as `.int`. Read through `WireFormat.decoder`, a number is
/// `.int` only when it was written as an integer that fits Int64; one written
/// with a fraction or exponent (`1.0`, `1e-400`) is `.double` (QUEUEKIT_SPEC
/// C-9). Any other JSONDecoder does not carry the number's text
/// (`WireNumberForms`), and through it a number reads as `.int` whenever Int64
/// can decode it.
public indirect enum CodableValue: Sendable, Codable, Hashable {
    case null
    case bool(Bool)
    case int(Int64)
    case double(Double)
    case string(String)
    case array([CodableValue])
    case object([String: CodableValue])

    public func encode(to encoder: Encoder) throws {
        var c = encoder.singleValueContainer()
        switch self {
        case .null: try c.encodeNil()
        case .bool(let v): try c.encode(v)
        case .int(let v): try c.encode(v)
        case .double(let v): try c.encode(v)
        case .string(let v): try c.encode(v)
        case .array(let v): try c.encode(v)
        case .object(let v): try c.encode(v)
        }
    }

    /// The longest coding path a decoded value may sit at (QUEUEKIT_SPEC I-6,
    /// C-9). Array indices count, so in a job file `extensions.k` is 2 and an
    /// array nested 99 deep under it puts its innermost array at 100.
    /// Without this bound, the recursive decode below overflows a 512 KiB
    /// cooperative-thread stack between 200 and 300 levels and kills the
    /// process; the JSON scanner's own limit (512) is too deep to stop it.
    /// 100 sits under both that crash point and serde_json's own limit of 128.
    static let maxCodingPathLength = 100

    public init(from decoder: Decoder) throws {
        let c = try decoder.singleValueContainer()
        guard decoder.codingPath.count <= Self.maxCodingPathLength else {
            throw DecodingError.dataCorruptedError(
                in: c, debugDescription: "value nested deeper than \(Self.maxCodingPathLength)")
        }
        if c.decodeNil() { self = .null; return }
        if let v = try? c.decode(Bool.self) { self = .bool(v); return }
        let forms = decoder.userInfo[WireNumberForms.userInfoKey] as? WireNumberForms
        // Int64 decodes any number that is exactly integral, `1.0` and `1e-400`
        // (which underflows to 0) included; the scan's record of how the number
        // was written decides. The lookup runs only for numbers Int64 decoded.
        if let v = try? c.decode(Int64.self), forms?.writtenAsInteger(at: decoder.codingPath) ?? true {
            self = .int(v); return
        }
        if let v = try? c.decode(Double.self) { self = .double(v); return }
        if let v = try? c.decode(String.self) { self = .string(v); return }
        if let v = try? c.decode([CodableValue].self) { self = .array(v); return }
        if let v = try? c.decode([String: CodableValue].self) { self = .object(v); return }
        // Foundation refuses a Double that underflows to zero (`1e-400`), so a
        // number written with a fraction or exponent is read from its text
        // (`1e-400` reads as 0.0). One beyond a Double's range (`1e400`) is
        // still refused (`WireJSONScan.outOfRangeReading`).
        if let text = forms?.fractionalText(at: decoder.codingPath),
           let v = WireJSONScan.outOfRangeReading(text) {
            self = .double(v); return
        }
        throw DecodingError.dataCorruptedError(
            in: c, debugDescription: "Unrecognised CodableValue")
    }
}
