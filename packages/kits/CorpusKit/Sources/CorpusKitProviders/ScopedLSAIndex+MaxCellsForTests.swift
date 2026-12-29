extension ScopedLSAIndex {
    /// The test seam for the full-vocabulary matrix budget: a test binds a
    /// smaller budget for its own task tree with `$maxCellsForTests.withValue`;
    /// nil (production) means `maxCells`. A task-local, so no process-wide
    /// state changes and parallel tests never see each other's budget. Public
    /// because GeniusLocusKit's tests import CorpusKitProviders without
    /// `@testable`.
    @TaskLocal public static var maxCellsForTests: Int? = nil
}
