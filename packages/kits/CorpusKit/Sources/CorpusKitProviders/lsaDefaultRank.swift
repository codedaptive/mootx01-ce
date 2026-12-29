// lsaDefaultRank.swift
//
// The LSA default rank (provider: LsaProvider.swift). The LSA dimension is
// the `rank` set at training time; this is its default.

/// Default latent-semantic rank k for LSA.
/// 64 dimensions is a standard choice for document retrieval (Deerwester
/// et al. 1990). Configurable at initialisation time.
public let lsaDefaultRank: Int = 64
