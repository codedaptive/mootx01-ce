#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift).
// appleNLProviderProjectionSeed.swift
//
// The FloatSimHash projection seed of `AppleNLProvider`.
//
// ## Projection seed
//
//   APPLE_NL_RAW_SEED = 0x4150_4E4C_5241_5731  ("APNLRAW1")
//   Distinct from nlEmbeddingProjectionSeed ("APNLEMB1") and
//   nlContextualEmbeddingProjectionSeed ("APNLCTX1") so this provider's
//   binary engrams key to their own storage partition (invariant I-4).
//
#if canImport(NaturalLanguage)
import NaturalLanguage
import Foundation
import CorpusKit
import EngramLib
import SubstrateML
import SynapseKit

/// FloatSimHash projection seed for AppleNLProvider.
///
/// Encodes "APNLRAW1" in ASCII bytes: 0x41='A', 0x50='P', 0x4E='N',
/// 0x4C='L', 0x52='R', 0x41='A', 0x57='W', 0x31='1'.
/// Must differ from `nlEmbeddingProjectionSeed` ("APNLEMB1") and
/// `nlContextualEmbeddingProjectionSeed` ("APNLCTX1") so this provider's
/// binary engrams partition to their own storage bucket (invariant I-4).
public let appleNLProviderProjectionSeed: UInt64 = 0x4150_4E4C_5241_5731
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
