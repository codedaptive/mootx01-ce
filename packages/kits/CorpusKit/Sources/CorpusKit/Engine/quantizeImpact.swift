import Foundation

public func quantizeImpact(_ value: Double) -> Int32 {
    if value.isNaN { return 0 }
    if value == .infinity { return .max }
    if value == -.infinity { return .min }
    let scaled = value * Double(invertedIndexQuantScale)
    let rounded = scaled.rounded(.toNearestOrEven)
    let clamped = max(Double(Int32.min), min(Double(Int32.max), rounded))
    return Int32(clamped)
}
