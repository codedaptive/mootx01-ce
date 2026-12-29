// UpgradeAbsentEstateTests+SchemaRefusal.swift
//
// The upgrade absent estate suite's schema refusal: a ledger row naming a schema
// this build neither upgrades nor serves stops the route at the schema step.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import LocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradeAbsentEstateTests {
    /// The schema step refuses an estate whose LocusKit ledger row names a schema this build
    /// neither upgrades nor serves, a pre-release 18 and a newer one alike, through the real
    /// entry: the failure is typed at the schema step with the refusal, no later step runs,
    /// and the rendered failure is the refusal's own text with no retry advice (a rerun of
    /// this binary refuses the same way). Stdout and the rendered text are the Rust port's
    /// bytes (`UpgradeFailure`'s Display, the schema step's `✗ schema upgrade` line): the
    /// refusal line is the step's only failure line, with no generic failure or retry line
    /// after it.
    @Test(arguments: [18, LocusKitSchema.version + 1])
    func upgradeRefusesNewerSchemaAtTheSchemaStepAndStops(unsupported newer: Int) async throws {
        let scratch = try Scratch(posture: .plaintext)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        // Only the ledger: the schema step reads its row before any schema open.
        try Self.execute("""
            CREATE TABLE _storagekit_migrations (kit_id TEXT PRIMARY KEY, version INTEGER NOT NULL);
            INSERT INTO _storagekit_migrations (kit_id, version) VALUES ('\(LocusKitSchema.kitID)', \(newer));
            """, at: scratch.record.databaseURL)
        let outcome = try await Self.runCapturingStdout(Provider())
        var refused = false
        if case .estateStep(.schema, .refused(.unsupportedSchema(newer)))? = outcome.thrown { refused = true }
        #expect(refused, "the schema step must refuse the newer schema, got \(String(describing: outcome.thrown))")
        let refusal = "refused: this estate is at LocusKit schema \(newer).\n"
            + "    This build upgrades schema \(LocusKitSchema.supportedUpgradeFloor) (CE 1.0.35/1.0.37) and serves schema "
            + "\(LocusKitSchema.version); nothing was changed.\n"
            + "    A pre-release development estate at 11–18 is moved to a supported version by the schema surgery "
            + "script, not by this build; a newer estate needs a newer build."
        #expect(outcome.stdout.contains("  ✗ schema upgrade \(refusal)\n"), "stdout: \(outcome.stdout)")
        #expect(!outcome.stdout.contains("to retry"), "the refusal carries its own advice; stdout: \(outcome.stdout)")
        #expect(!outcome.stdout.contains("schema upgrade failed"),
                "the refusal is not reported again as a generic failure; stdout: \(outcome.stdout)")
        #expect(!outcome.stdout.contains("matrix records") && !outcome.stdout.contains("model packages:"),
                "no step after the schema step may run; stdout: \(outcome.stdout)")
        let failure = try #require(outcome.thrown)
        let rendered = String(describing: failure)
        #expect(rendered == "upgrade estate step schema failed: \(refusal)")
        #expect(!rendered.contains("to retry"), "a rerun of this binary refuses the same way")
    }
}
#endif
