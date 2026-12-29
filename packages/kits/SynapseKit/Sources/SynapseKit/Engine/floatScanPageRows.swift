import Foundation

/// Rows per page for a probe of `dim` floats under `budgetBytes`:
/// `budget / (4·dim + overhead)`, clamped to
/// `kFloatScanMinPageRows...kFloatScanMaxPageRows`. The Rust port uses the
/// same constants and the same formula. Saturating arithmetic: a `dim` so
/// large that `4·dim` overflows is the widest possible row, so it floors at
/// the minimum page instead of trapping.
internal func floatScanPageRows(dim: Int, budgetBytes: Int) -> Int {
    let (wide, wideOverflow) = dim.multipliedReportingOverflow(by: 4)
    let (rowBytes, rowOverflow) = wide.addingReportingOverflow(kFloatScanRowOverheadBytes)
    let perRow = (wideOverflow || rowOverflow) ? Int.max : rowBytes
    return min(max(budgetBytes / perRow, kFloatScanMinPageRows), kFloatScanMaxPageRows)
}
