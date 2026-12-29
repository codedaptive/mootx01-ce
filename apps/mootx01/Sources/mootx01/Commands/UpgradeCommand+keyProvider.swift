// UpgradeCommand+keyProvider.swift
//
// The task-local registered-estate key custody the parameterless `run()`
// hands to `run(provideKey:)`.

import Foundation
import GeniusLocusKit

extension UpgradeCommand {
    /// The registered-estate key custody the parameterless entry hands to the execution body.
    ///
    /// On macOS the default is Keychain custody (`EstateOpenPosture.provideKeyWithOrigin(for:)`),
    /// providing keys before encrypted manifest writes for absent or empty registered SQLite
    /// estates; elsewhere there is no provider and the default is nil. It is a
    /// task-local so a test can bind a counting stub around the real `run()` entry and prove
    /// `run()` forwards custody, without reaching the Keychain. Reading the default
    /// outside any binding shows the production provider; it must never be invoked in tests.
    /// Every route forwards custody through `performEstateStep` to its refresh-manifest step. Through `run()`,
    /// `UpgradeForwardingRouteTests` counts calls for converge-only, up-to-date and re-exec fallback;
    /// `UpgradeAbsentEstateTests` covers `--backfill-only` with the same counting-provider check.
    @TaskLocal static var keyProvider: (@Sendable (EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))? = {
        #if os(macOS)
        return { try EstateOpenPosture.provideKeyWithOrigin(for: $0) }
        #else
        return nil
        #endif
    }()
}
