// ConflictNormalize.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

// MARK: - Normalizers

/// Deterministic normalization helpers (SUBSTRATEML_SPEC §5.27, Canonical
/// serialization). No locale, no Date().
public enum ConflictNormalize {

    /// NFC + trim + collapse internal whitespace to single spaces.
    public static func collapse(_ raw: String) -> String {
        let nfc = raw.precomposedStringWithCanonicalMapping
        let trimmed = nfc.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.split(whereSeparator: { $0 == " " || $0 == "\t" || $0 == "\n" || $0 == "\r" })
            .joined(separator: " ")
    }

    /// Enum-token canonical form: collapsed + lowercased.
    public static func enumToken(_ raw: String) -> String {
        collapse(raw).lowercased()
    }

    /// Dimension/key canonical form for registry lookup and coordinate
    /// identity: collapsed + lowercased.
    public static func dimensionKey(_ raw: String) -> String {
        collapse(raw).lowercased()
    }

    /// Strict ISO date `YYYY-MM-DD` only; anything else (including
    /// ambiguous `03/04/26`) is nil → parse_ambiguous upstream.
    public static func isoDate(_ raw: String) -> (Int, Int, Int)? {
        let s = collapse(raw)
        let parts = s.split(separator: "-", omittingEmptySubsequences: false)
        guard parts.count == 3,
              parts[0].count == 4, parts[1].count == 2, parts[2].count == 2,
              let y = Int(parts[0]), let m = Int(parts[1]), let d = Int(parts[2]),
              (1...12).contains(m), (1...31).contains(d) else { return nil }
        return (y, m, d)
    }

    /// USD decimal with exact `k`/`m` suffix scaling (×1e3 / ×1e6) and
    /// an optional `USD`/`$` marker. `1.5m USD` → d:1500000. Exact
    /// integer arithmetic only.
    ///
    /// Fails closed on overflow: every multiply and add below reports
    /// overflow and returns nil, so a value too large for `Int64`
    /// mantissa is refused exactly as an unparseable one is. This is an
    /// overflow guard, not a range policy — `Int64.max` with no scaling
    /// suffix is still accepted.
    public static func usdDecimal(_ raw: String) -> TypedConflictValue? {
        var s = collapse(raw).lowercased()
        s = s.replacingOccurrences(of: "usd", with: "")
        s = s.replacingOccurrences(of: "$", with: "")
        s = s.replacingOccurrences(of: ",", with: "")
        s = s.trimmingCharacters(in: .whitespaces)
        var multiplier: Int64 = 1
        if s.hasSuffix("k") { multiplier = 1_000; s = String(s.dropLast()) }
        else if s.hasSuffix("m") { multiplier = 1_000_000; s = String(s.dropLast()) }
        s = s.trimmingCharacters(in: .whitespaces)
        guard !s.isEmpty else { return nil }
        let negative = s.hasPrefix("-")
        if negative { s = String(s.dropFirst()) }
        let pieces = s.split(separator: ".", omittingEmptySubsequences: false)
        guard pieces.count <= 2, pieces.allSatisfy({ !$0.isEmpty && $0.allSatisfy(\.isNumber) })
        else { return nil }
        guard let intPart = Int64(pieces[0]) else { return nil }
        var mantissa = intPart
        var scale = 0
        if pieces.count == 2 {
            let frac = pieces[1]
            guard frac.count <= 6, let fracVal = Int64(frac) else { return nil }
            scale = frac.count
            var scaled = mantissa
            for _ in 0..<scale {
                let (shifted, shiftOverflow) = scaled.multipliedReportingOverflow(by: 10)
                guard !shiftOverflow else { return nil }
                scaled = shifted
            }
            let (combined, addOverflow) = scaled.addingReportingOverflow(fracVal)
            guard !addOverflow else { return nil }
            mantissa = combined
        }
        // Fold the multiplier into the mantissa; the scale is unchanged. No
        // reduction here: `canonicalBytes` strips trailing fraction zeros at
        // serialization, so the exact (mantissa, scale) pair is kept.
        let (folded, foldOverflow) = mantissa.multipliedReportingOverflow(by: multiplier)
        guard !foldOverflow else { return nil }
        mantissa = folded
        // Unchecked negation is safe here: `mantissa` is built only from
        // digit-string parses (the sign was stripped above) and the
        // overflow-checked steps, so it is in `0...Int64.max` and can never
        // be `Int64.min`, the one value whose negation traps.
        if negative { mantissa = -mantissa }
        return .decimal(mantissa: mantissa, scale: UInt8(scale))
    }

    /// Exact duration: `<n>h`/`<n> h`/`<n>min`/`<n>s` → seconds; whole
    /// units only.
    ///
    /// Fails closed on overflow: the unit multiply reports overflow and
    /// returns nil, so a value that does not fit in `Int64` seconds is
    /// refused exactly as an unparseable one is. This is an overflow
    /// guard, not a range policy — `Int64.max` seconds is still accepted
    /// through the `s` suffix, whose multiplier is 1.
    public static func duration(_ raw: String) -> TypedConflictValue? {
        let s = collapse(raw).lowercased().replacingOccurrences(of: " ", with: "")
        func value(_ suffix: String, _ mult: Int64) -> TypedConflictValue? {
            guard s.hasSuffix(suffix), let n = Int64(s.dropLast(suffix.count))
            else { return nil }
            let (seconds, overflow) = n.multipliedReportingOverflow(by: mult)
            guard !overflow else { return nil }
            return .duration(seconds: seconds)
        }
        return value("min", 60) ?? value("h", 3600) ?? value("s", 1)
    }
}
