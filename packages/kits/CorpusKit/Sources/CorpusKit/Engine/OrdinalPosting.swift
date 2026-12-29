// OrdinalPosting.swift
//
// The inverted index's posting: an item ordinal (ItemOrdinal.swift) and its
// quantized impact.

/// One posting inside the index: the item's ordinal and its quantized impact.
struct OrdinalPosting {
    let ordinal: ItemOrdinal
    let impact: Int32
}
