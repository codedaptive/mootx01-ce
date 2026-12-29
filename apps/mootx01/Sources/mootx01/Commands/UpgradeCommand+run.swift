// UpgradeCommand+run.swift
//
// The parameterless `run()` entry: `run(provideKey:)` with the production
// key provider.

import Foundation

extension UpgradeCommand {
    /// Execute upgrade with the owner's production key provider (`keyProvider`).
    func run() async throws {
        try await run(provideKey: Self.keyProvider)
    }
}
