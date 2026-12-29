#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift).
// neuralEmbedProjectionSeed.swift
//
// The FloatSimHash projection seed of `NeuralEmbedProvider`.
//
// ## Projection seed
//
//   NEURAL_EMBED_SEED = 0x4E45_5545_4D42_4431  ("NEUEMBD1")
//   Distinct from every other provider seed so binary engrams key to
//   their own storage partition (invariant I-4 of CORPUSKIT_SPEC).

#if canImport(NaturalLanguage)
import NaturalLanguage
import Foundation
import CorpusKit
import EngramLib
import SubstrateML
import SynapseKit

/// FloatSimHash projection seed for NeuralEmbedProvider.
///
/// Encodes "NEUEMBD1" in ASCII bytes: 0x4E='N', 0x45='E', 0x55='U',
/// 0x45='E', 0x4D='M', 0x42='B', 0x44='D', 0x31='1'. Must differ from
/// every other provider projection seed so this provider's binary
/// engrams partition to their own storage bucket (invariant I-4).
public let neuralEmbedProjectionSeed: UInt64 = 0x4E45_5545_4D42_4431
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
