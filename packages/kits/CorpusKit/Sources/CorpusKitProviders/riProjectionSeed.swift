// riProjectionSeed.swift
//
// The Random Indexing FloatSimHash projection seed (provider: RandomIndexingProvider.swift).

/// FloatSimHash projection seed for Random Indexing. Encodes "RI_V1_MX"
/// in ASCII. Must not drift from the Rust constant RI_PROJECTION_SEED.
public let riProjectionSeed: UInt64 = 0x5249_5F56_315F_4D58
