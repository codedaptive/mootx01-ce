import Foundation

extension ModelProcessPolicy {
    public static func gpuBarred(rule: EngineRefusalRule, unit: ModelComputeUnit, refusedInProcess: Bool) -> Bool {
        unit == .gpu && rule == .wait && refusedInProcess
    }
}
