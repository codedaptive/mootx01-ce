import Foundation

struct MootAIChildKey: Hashable, Comparable, Sendable {
    let model: String
    let startUnit: ModelComputeUnit?

    init(model: String, startUnit: ModelComputeUnit?) {
        self.model = model
        self.startUnit = startUnit == .neuralEngine ? nil : startUnit
    }

    static func < (lhs: MootAIChildKey, rhs: MootAIChildKey) -> Bool {
        (lhs.model, lhs.rank) < (rhs.model, rhs.rank)
    }

    private var rank: Int {
        guard let startUnit else { return 0 }
        return (ModelComputeUnit.allCases.firstIndex(of: startUnit) ?? 0) + 1
    }
}
