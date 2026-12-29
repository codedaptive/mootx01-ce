// MLBench/measureLLMCalibration.swift
//
// Times LLMCalibrationCurve observe, ECE and Brier score.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureLLMCalibration(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for nObs in [100, 1_000, 10_000] {
        var curve = LLMCalibrationCurve()
        var local = SplitMix64SW(seed: DEFAULT_SEED)
        for _ in 0..<nObs {
            curve.observe(claimedConfidence: local.nextF32(), actualOutcome: local.next() & 1 == 0)
        }
        var t = timeLoop(warmupNs: wu, measureNs: me) { curve.observe(claimedConfidence: 0.75, actualOutcome: true) }
        out.append(make("llm_calibration_observe", "warm_obs=\(nObs)", t))
        t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(curve.expectedCalibrationError()) }
        out.append(make("llm_calibration_ece", "warm_obs=\(nObs)", t))
        t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(curve.brierScore()) }
        out.append(make("llm_calibration_brier", "warm_obs=\(nObs)", t))
    }
    return out
}
