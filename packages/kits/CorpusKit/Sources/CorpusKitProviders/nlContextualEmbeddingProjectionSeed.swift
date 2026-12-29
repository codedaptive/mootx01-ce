#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift).
// nlContextualEmbeddingProjectionSeed.swift
//
// The FloatSimHash projection seed of `NLContextualEmbeddingProvider`.
//
// ## Projection seed
//
//   NL_CONTEXTUAL_SEED = 0x4150_4E4C_4354_5831  ("APNLCTX1")
//   Distinct from nlEmbeddingProjectionSeed and all other provider seeds
//   so that contextual-embedding engrams key to their own storage bucket.

#if canImport(NaturalLanguage)
import NaturalLanguage
import Foundation
import CorpusKit
import EngramLib
import SubstrateKernel
import SubstrateML
import SynapseKit

/// FloatSimHash projection seed for NLContextualEmbeddingProvider.
///
/// Encodes "APNLCTX1" in ASCII bytes. Must not match any other provider's
/// seed — in particular, must differ from `nlEmbeddingProjectionSeed`
/// ("APNLEMB1") so contextual and sentence-embedding engrams key to
/// separate storage partitions (invariant I-4 of CORPUSKIT_SPEC).
public let nlContextualEmbeddingProjectionSeed: UInt64 = 0x4150_4E4C_4354_5831
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
