// SimHashInput.swift

import Foundation

// MARK: - Input-vector assembly helpers
//
// Per cookbook § 3.2–§ 3.5, each block has a specific input vector
// shape. These helpers build the canonical input vectors from
// row-level fields. They are part of the reference implementation
// because the input encoding is part of the spec; a mismatched
// encoding would silently produce incompatible fingerprints.

/// Input-vector encoders for the SimHash block families. The encoding is
/// part of the spec: a mismatched encoding produces incompatible
/// fingerprints.
public enum SimHashInput {

    /// Block 0 input: concatenation of the three Int64 bitmap
    /// columns (192 bits total). The result is exactly three
    /// 64-bit words in adjective-operational-provenance order.
    public static func bitmap(adjective: UInt64,
                              operational: UInt64,
                              provenance: UInt64) -> [UInt64] {
        return [adjective, operational, provenance]
    }

    /// Block 1 input (cookbook § 3.3): 64 bits assembled as
    ///   bits 0–15    UDC code prefix FNV-1a (16 bits)
    ///   bits 16–31   Q-ID direct FNV-1a (16 bits)
    ///   bits 32–63   Q-ID subclass closure XOR-FNV (32 bits)
    ///
    /// The caller supplies these three pre-computed components.
    public static func lattice(udcPrefixHash: UInt16,
                                qidDirectHash: UInt16,
                                qidClosureHash: UInt32) -> [UInt64] {
        var w: UInt64 = 0
        w |= UInt64(udcPrefixHash)
        w |= UInt64(qidDirectHash) << 16
        w |= UInt64(qidClosureHash) << 32
        return [w]
    }

    /// Block 2 input (cookbook § 3.4): 64 bits assembled as
    ///   bits 0–15    lineage_id FNV-1a (16 bits)
    ///   bits 16–23   capture-week bucket (8 bits)
    ///   bits 24–31   defer-pattern hash (8 bits)
    ///   bits 32–39   completion bucket (8 bits)
    ///   bits 40–63   behavioral-recency vector (24 bits)
    public static func lineageTemporal(lineageHash: UInt16,
                                        captureWeekBucket: UInt8,
                                        deferPatternHash: UInt8,
                                        completionBucket: UInt8,
                                        behavioralRecency: UInt32) -> [UInt64] {
        var w: UInt64 = 0
        w |= UInt64(lineageHash)
        w |= UInt64(captureWeekBucket) << 16
        w |= UInt64(deferPatternHash) << 24
        w |= UInt64(completionBucket) << 32
        w |= (UInt64(behavioralRecency) & 0xFF_FFFF) << 40
        return [w]
    }

    /// Block 3 input (cookbook § 3.5): 64 bits assembled as
    ///   bits 0–5     provenance channel (6 bits)
    ///   bits 6–11    source_type (6 bits)
    ///   bits 12–17   capture_channel (6 bits)
    ///   bits 18–23   sensitivity (6 bits)
    ///   bits 24–31   estate-uuid hash (8 bits)
    ///   bits 32–63   stream-source bitset for AmbientSamples (32
    ///                bits; zero for non-AmbientSample nouns)
    public static func channelSource(channel: UInt8,
                                       sourceType: UInt8,
                                       captureChannel: UInt8,
                                       sensitivity: UInt8,
                                       estateUUIDHash: UInt8,
                                       streamSourceBitset: UInt32) -> [UInt64] {
        var w: UInt64 = 0
        w |= UInt64(channel & 0x3F)
        w |= UInt64(sourceType & 0x3F) << 6
        w |= UInt64(captureChannel & 0x3F) << 12
        w |= UInt64(sensitivity & 0x3F) << 18
        w |= UInt64(estateUUIDHash) << 24
        w |= UInt64(streamSourceBitset) << 32
        return [w]
    }
}
