import Foundation

extension ModelLoadStatus {
    public static func movingUpReason(to unit: ModelComputeUnit) -> String {
        "compiled entry in place on \(unit.rawValue); moving up between requests"
    }

    public var moveUpUnit: ModelComputeUnit? {
        guard state == .runningLower else { return nil }
        return ModelComputeUnit.allCases.first { reason == Self.movingUpReason(to: $0) }
    }
}
