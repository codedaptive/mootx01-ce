import Foundation
import Synchronization

extension ModelProcessPolicy {
    private static let floor = Mutex<ModelComputeUnit?>(nil)

    public static var startUnit: ModelComputeUnit? {
        get { floor.withLock { $0 } }
        set { floor.withLock { $0 = newValue } }
    }

    public static func startingUnit(preferring: ModelComputeUnit, startUnit: ModelComputeUnit?) -> ModelComputeUnit {
        guard let startUnit, preferring.fallbackOrder.contains(startUnit) else { return preferring }
        return startUnit
    }

    static func startUnitReason(placedOn unit: ModelComputeUnit?, startUnit: ModelComputeUnit?) -> String? {
        guard startUnit != nil, let unit, unit != .neuralEngine else { return nil }
        return "started on the \(unit.rawValue) (--start-unit)"
    }
}
