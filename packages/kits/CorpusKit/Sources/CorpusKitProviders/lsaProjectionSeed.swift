// lsaProjectionSeed.swift
//
// The LSA FloatSimHash projection seed (provider: LsaProvider.swift).

/// FloatSimHash projection seed for LSA. Encodes "LSA_V1_M" in ASCII.
/// MUST differ from riProjectionSeed so LSA
/// engrams key to a separate storage bucket when both providers
/// coexist in one estate. Must not drift from the Rust constant
/// LSA_PROJECTION_SEED.
public let lsaProjectionSeed: UInt64 = 0x4C53415F56315F4D
