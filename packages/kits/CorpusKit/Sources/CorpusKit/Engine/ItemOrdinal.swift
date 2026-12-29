// ItemOrdinal.swift
//
// The inverted index's internal item ordinal.

// MARK: - Item ordinals (internal)

/// Dense item ordinal: an index's items numbered 0..<n in ascending order of
/// their item-id strings, assigned at build (`InvertedIndex.init`). Comparing
/// ordinals is comparing item ids, so every traversal, pivot, tie-break and heap
/// decision reads integers instead of UUID strings.
typealias ItemOrdinal = UInt32
