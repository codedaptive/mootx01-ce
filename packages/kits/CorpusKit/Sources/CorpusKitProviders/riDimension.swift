// riDimension.swift
//
// The Random Indexing vector dimension (provider: RandomIndexingProvider.swift).

/// Default dimensionality of index vectors and context vectors.
/// 2048 gives a good accuracy/memory trade-off for a resident
/// estate (2048 × 4 bytes = 8 KB per term in the vocab table).
public let riDimension: Int = 2048
