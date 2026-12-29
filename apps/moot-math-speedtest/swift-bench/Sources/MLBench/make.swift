// MLBench/make.swift
//
// Builds a Measurement from a timeLoop result.

func make(_ algo: String, _ params: String, _ t: (Int, UInt64, UInt64, UInt64)) -> Measurement {
    return Measurement(algorithm: algo, params: params, iterations: t.0,
                       nsPerCallMin: t.1, nsPerCallMean: t.2, nsPerCallStddev: t.3)
}
