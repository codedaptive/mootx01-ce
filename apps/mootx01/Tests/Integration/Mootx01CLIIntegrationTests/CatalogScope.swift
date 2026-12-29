// CatalogScope.swift
//
// A recursive Swift Testing trait that gives each test case its own install
// catalog: a fresh temporary root `mootx01-catalog-scope-<UUID>` with a
// `config` directory inside, bound as `EstateCatalog.scopedConfigurationDirectory`
// (and the root as `CatalogScope.root`) for the test's task tree, and removed
// after the test. The binding is task-local: a detached task or a thread the
// test starts does not inherit it, and reads the process-wide catalog instead.

import Foundation
@_spi(Testing) import GeniusLocusKit
import Testing

struct CatalogScope: SuiteTrait, TestTrait, TestScoping {
    /// The current test case's temporary root; nil outside a scoped test.
    @TaskLocal static var root: URL?

    var isRecursive: Bool { true }

    func provideScope(
        for test: Test, testCase: Test.Case?, performing function: @Sendable () async throws -> Void
    ) async throws {
        guard testCase != nil else { return try await function() }
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-catalog-scope-\(UUID().uuidString)", isDirectory: true)
        let config = root.appendingPathComponent("config", isDirectory: true)
        try FileManager.default.createDirectory(at: config, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        try await Self.$root.withValue(root) {
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(config) {
                try await function()
            }
        }
    }
}
