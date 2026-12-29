// riNonzeros.swift
//
// The Random Indexing index-vector nonzero count (provider: RandomIndexingProvider.swift).

/// Number of nonzero ternary (±1) entries in each term's index vector.
/// 10 out of 2048 ≈ 0.5 % density; empirically sufficient for RI.
public let riNonzeros: Int = 10
