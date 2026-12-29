// PersistedCountsReference+Flags.swift
//
// The boolean state of a counts reference, as bits of its `flags` Int64
// bitmap. The store persists only the subsumed bit (bit 0), as the row's `ext`
// marker {"kind":"subsumed"}; the bitmap itself is held in memory only, and no
// other bit is stored.

public extension PersistedCountsReference {

    // ASSIGNED BITS — never change a value, never reuse a position.
    // bit 0:      flagSubsumed — the content is already in the replacement
    //             base counts, so its delayed admission must not fold it again
    // bits 1-62:  reserved
    // bit 63:     never used (the Int64 sign bit)

    static let flagSubsumed: Int64 = 1 << 0

    var isSubsumed: Bool { flags & Self.flagSubsumed != 0 }
}
