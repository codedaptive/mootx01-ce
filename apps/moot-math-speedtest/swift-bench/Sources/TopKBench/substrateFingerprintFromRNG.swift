// TopKBench/substrateFingerprintFromRNG.swift
//
// A random SubstrateTypes fingerprint drawn from the bench RNG.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

func substrateFingerprintFromRNG(_ rng: inout Harness.SplitMix64) -> SubstrateTypes.Fingerprint256 {
    return SubstrateTypes.Fingerprint256(block0: rng.next(), block1: rng.next(),
                                         block2: rng.next(), block3: rng.next())
}
