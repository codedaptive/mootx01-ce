import Foundation

/// Level multiplier for probabilistic level assignment: 1/ln(M).
/// Controls the expected number of layers; smaller mL = fewer, denser layers.
let hnswML: Double = 1.0 / log(Double(hnswM))
