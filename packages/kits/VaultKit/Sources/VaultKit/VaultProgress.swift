import Foundation

/// Progress callback: `(processed, total)`, records or notes done so far out of the run's total.
///
/// Palace and JSON-seed imports fire it every 10 processed records and once at the end;
/// an Obsidian export fires it every 100 notes written and at the last note. Other paths
/// that accept it do not call it.
///
/// An import's callback can run while that import holds the estate's `EstateImportExclusion`,
/// so it must not start an import into the same estate and wait for it: that import would
/// wait on the caller.
public typealias VaultProgress = @Sendable (Int, Int) -> Void
