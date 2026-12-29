package enum CandidateWindow {
    package static let overflowMessage = "candidate window exceeds the representable bound"

    /// max(limit × 4, floor), saturating at Int.max instead of trapping.
    package static func initial(limit: Int, floor: Int) -> Int {
        let (product, overflow) = limit.multipliedReportingOverflow(by: 4)
        return max(overflow ? Int.max : product, floor)
    }

    /// k × 2, or nil when the product would overflow Int.
    package static func doubled(_ k: Int) -> Int? {
        let (product, overflow) = k.multipliedReportingOverflow(by: 2)
        return overflow ? nil : product
    }
}
