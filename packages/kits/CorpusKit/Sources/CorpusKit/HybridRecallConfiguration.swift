// HybridRecallConfiguration.swift
//
// Lane weights, RRF constant and optional MMR of one `HybridRecall.recall` call.

public struct HybridRecallConfiguration: Sendable {
    public var vectorWeight: Double
    public var keywordWeight: Double
    public var rrfK: Double            // RRF constant (Cormack et al. recommend 60)
    public var mmrLambda: Double?      // optional MMR diversification (nil disables)

    public init(
        vectorWeight: Double = 0.6,
        keywordWeight: Double = 0.4,
        rrfK: Double = 60,
        mmrLambda: Double? = nil
    ) {
        self.vectorWeight = vectorWeight
        self.keywordWeight = keywordWeight
        self.rrfK = rrfK
        self.mmrLambda = mmrLambda
    }
}
