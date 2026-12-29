@testable import CorpusKitProviders
import Testing

/// The wing build's matrix budget: the pure fit check and the task-local test seam.
/// Twin names pair with the Rust tests in `rust-providers/src/scoped_lsa_max_cells.rs`.
@Suite("Scoped LSA matrix budget")
struct ScopedLSAIndexMaxCellsTests {
    @Test("a matrix of exactly the budget's cells fits")
    func matrixFitsAtTheBudget() {
        #expect(ScopedLSAIndex.matrixFits(documents: 3, vocabulary: 4, budget: 12))
    }

    @Test("a matrix one cell over the budget is refused")
    func matrixRefusedAtBudgetPlusOne() {
        #expect(!ScopedLSAIndex.matrixFits(documents: 3, vocabulary: 4, budget: 11))
    }

    @Test("a cell count that overflows Int is refused, whatever the budget")
    func matrixRefusedOnOverflow() {
        #expect(!ScopedLSAIndex.matrixFits(documents: Int.max, vocabulary: 2, budget: Int.max))
    }

    @Test("outside any scope the budget in force is the production 2,000,000 cells")
    func defaultBudgetIsTheProductionValue() {
        #expect(ScopedLSAIndex.maxCells == 2_000_000)
        #expect(ScopedLSAIndex.maxCellsForTests == nil)
        #expect(ScopedLSAIndex.matrixBudget == 2_000_000)
    }

    @Test("a scoped budget holds inside its scope and ends with it")
    func scopedBudgetHoldsOnlyInsideItsScope() {
        ScopedLSAIndex.$maxCellsForTests.withValue(11) {
            #expect(ScopedLSAIndex.matrixBudget == 11)
        }
        #expect(ScopedLSAIndex.matrixBudget == 2_000_000)
    }
}
