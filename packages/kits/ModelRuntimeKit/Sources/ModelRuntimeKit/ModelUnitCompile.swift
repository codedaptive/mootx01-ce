import Foundation

public struct ModelUnitCompile: Sendable, Equatable {
    public enum Outcome: Sendable, Equatable {
        case compiled
        case alreadyCompiled
        case nothingToCompile
        case failed(String)
        case barredByEngineRefusal
    }

    public let model: String
    public let unit: ModelComputeUnit
    public let outcome: Outcome

    public init(model: String, unit: ModelComputeUnit, outcome: Outcome) {
        self.model = model
        self.unit = unit
        self.outcome = outcome
    }
}
