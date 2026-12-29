import Foundation

/// The four substrate operations a migration recipe sequences, abstracted
/// so the orchestration is portable and testable without an estate.
///
/// The orchestration does not know which conformer backs it. The test fake is
/// the only conformer today. `MigrationBenchmark.run` calls the GLK verbs
/// directly and does not go through this seam. `AnyObject` so a conformer can
/// record call state by reference without `inout` threading.
public protocol RecipeSubstrate: AnyObject {
    /// Derive a COW branch for `planName`; return its branch id.
    func deriveBranch(planName: String) -> String

    /// Capture one entry into `branchID`; return the minted drawer id.
    /// Capture mints a fresh id, which is why the recipe correlates the
    /// benchmark corpus to minted ids rather than origin ids.
    func capture(
        branchID: String,
        content: String,
        room: String,
        latticeCode: String,
        embeddingModelID: String,
        sensitivity: Int
    ) -> String

    /// Benchmark `branchID` against `corpus` (the captured entries, keyed
    /// by minted id); return the recall-fidelity outcome.
    func benchmark(
        branchID: String,
        corpus: [MigrationOrchestration.CorpusEntry]
    ) -> MigrationOrchestration.BenchmarkOutcome

    /// Mark `branchID` disqualified, recording `reason` on it. The branch is
    /// not discarded: it stays in the substrate with its rows, and only a
    /// confirmed discard releases it. Called once per disqualified plan,
    /// after ranking, and never for a survivor.
    func disqualifyBranch(branchID: String, reason: String)
}
