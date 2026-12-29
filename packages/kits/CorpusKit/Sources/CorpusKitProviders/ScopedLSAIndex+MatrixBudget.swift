extension ScopedLSAIndex {
    /// The budget in force: `maxCellsForTests ?? maxCells`.
    static var matrixBudget: Int { maxCellsForTests ?? maxCells }

    /// Whether a documents x vocabulary matrix fits `budget` cells; a cell count
    /// that overflows `Int` never fits.
    static func matrixFits(documents: Int, vocabulary: Int, budget: Int) -> Bool {
        let (cells, overflow) = documents.multipliedReportingOverflow(by: vocabulary)
        return !overflow && cells <= budget
    }
}
