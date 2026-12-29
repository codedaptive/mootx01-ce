import Foundation

extension ModelHost {
    public static func adoptStartUnit(_ unit: ModelComputeUnit?) {
        ModelProcessPolicy.startUnit = unit
    }
}
