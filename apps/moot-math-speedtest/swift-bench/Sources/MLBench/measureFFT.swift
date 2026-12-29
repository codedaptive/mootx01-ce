// MLBench/measureFFT.swift
//
// Times FFT.forward and FFT.magnitudeSpectrum.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureFFT(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for n in [64, 256, 1024, 4096, 16384] {
        var input: [Double] = []
        input.reserveCapacity(n)
        for i in 0..<n { input.append(sin(Double(i) * 0.1)) }
        let t1 = timeLoop(warmupNs: wu, measureNs: me) { blackHole(FFT.forward(real: input)) }
        out.append(make("fft_forward", "n=\(n)", t1))
        let t2 = timeLoop(warmupNs: wu, measureNs: me) { blackHole(FFT.magnitudeSpectrum(real: input)) }
        out.append(make("fft_magnitude_spectrum", "n=\(n)", t2))
    }
    return out
}
