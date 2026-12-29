// invertedIndexBlockSize.swift
//
// The pinned Block-Max WAND block size.

/// Block size for Block-Max WAND (BMW). Pinned config — different values give
/// the same *results* but different trace behavior, so pin it for conformance.
/// Retrieval algorithms reference §2.7: "block_size is pinned config."
public let invertedIndexBlockSize: Int = 128
