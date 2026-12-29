// TopKBench/fingerprintFromRNG.swift
//
// A random reference fingerprint drawn from the bench RNG.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

func fingerprintFromRNG(_ rng: inout Harness.SplitMix64) -> GeniusLocusReference.Fingerprint256 {
    return GeniusLocusReference.Fingerprint256(block0: rng.next(), block1: rng.next(),
                                               block2: rng.next(), block3: rng.next())
}
