#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift).
// nlEmbeddingProjectionSeed.swift
//
// The FloatSimHash projection seed of `NLEmbeddingProvider`.
//
// ## Projection seed
//
//   NL_EMBEDDING_SEED = 0x4150_4E4C_454D_4231  ("APNLEMB1")
//   Distinct from all other provider seeds so that storage keys
//   (model_id partition in the vectors table) never collide.

#if canImport(NaturalLanguage)
import NaturalLanguage
import Foundation
import CorpusKit
import EngramLib
import SubstrateKernel
import SubstrateML
import SynapseKit

/// FloatSimHash projection seed for NLEmbeddingProvider.
///
/// Encodes "APNLEMB1" in ASCII bytes. Must not match any other
/// provider's seed so NL-embedding engrams key to a separate storage
/// bucket and are never compared against RI, LSA, or deterministic
/// engrams (per invariant I-4 of CORPUSKIT_SPEC).
public let nlEmbeddingProjectionSeed: UInt64 = 0x4150_4E4C_454D_4231
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
