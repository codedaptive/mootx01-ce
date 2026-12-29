// migrationBenchmark.swift
//
// A MigrationBenchmark recipe whose branch derivation is a fake, for the telemetry suites.

@testable import CognitionKit

/// MigrationBenchmark whose branch derivation returns a fresh in-memory
/// `FakeBranchHandle` named for the plan, as NeuronKit derives an empty COW
/// branch of an empty estate. Captures and the benchmark recall run on it.
func migrationBenchmark() -> MigrationBenchmark {
    var recipe = MigrationBenchmark()
    recipe.deriveBranchHook = { name, _, _, _ in FakeBranchHandle(name: name) }
    return recipe
}
