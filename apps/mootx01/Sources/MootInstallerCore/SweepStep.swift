import Foundation

public enum SweepStep: Equatable, Sendable {
    case ingest, skip

    public static func decide(carriedAll: Bool, answer: () -> PromptAnswer) -> (step: SweepStep, carriedAll: Bool) {
        if carriedAll { return (.ingest, true) }
        switch answer() {
        case .all: return (.ingest, true)
        case .yes: return (.ingest, false)
        case .no: return (.skip, false)
        }
    }
}
