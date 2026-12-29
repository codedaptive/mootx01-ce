// UpgradeEstateStepResultRenderedTextTests.swift
//
// The text a typed upgrade failure renders at the CLI boundary, byte for byte
// with the Rust port, and where it carries retry advice.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import LocusKitSchemaMigrations
@testable import mootx01

extension DrainClosesEstateTests {
@Suite("Upgrade estate step result propagation: rendered text")
struct UpgradeEstateStepResultRenderedTextTests {
    private typealias Injected = UpgradeEstateStepResultSupport.Injected

    @Test("the rendered failure advises a retry only where a rerun can clear it",
          arguments: [11, 18, LocusKitSchema.version + 1])
    func renderedFailureText(unsupported found: Int) {
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.vaultClassBackfill, cause: .thrown(Injected.owner(7))))
                == "upgrade estate step vault-class-backfill failed: owner(7). Run `mootx01 upgrade` to retry.")
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.schema, cause: .refused(.unsupportedSchema(found))))
                == "upgrade estate step schema failed: refused: this estate is at LocusKit schema \(found).\n"
                + "    This build upgrades schema \(LocusKitSchema.supportedUpgradeFloor) (CE 1.0.35/1.0.37) and serves schema "
                + "\(LocusKitSchema.version); nothing was changed.\n"
                + "    A pre-release development estate at 11–18 is moved to a supported version by the schema surgery "
                + "script, not by this build; a newer estate needs a newer build.")
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(
                    .schema, cause: .refused(.schemaVersionMismatch(expected: 23, found: 22))))
                == "upgrade estate step schema failed: expected LocusKit schema 23 after the hop, found 22. Run `mootx01 upgrade` to retry.")
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.schema, cause: .refused(.daemonWouldNotStop)))
                == "upgrade estate step schema failed: the resident daemon could not be quiesced. Run `mootx01 upgrade` to retry.")
        // A launched child's exit renders as Rust's `ExitStatus` Display.
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.childConvergence, cause: .refused(.childFailed(.code(1)))))
                == "upgrade estate step child-convergence failed: exit status: 1. Run `mootx01 upgrade` to retry.")
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.childConvergence, cause: .refused(.childFailed(.signal(9)))))
                == "upgrade estate step child-convergence failed: signal: 9 (SIGKILL). Run `mootx01 upgrade` to retry.")
        #expect(UpgradeCommand.ChildExit.signal(SIGTERM).description == "signal: 15 (SIGTERM)")
        #expect(UpgradeCommand.ChildExit.signal(64).description == "signal: 64", "a signal Rust does not name has no name")
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(
                    .densePoolingConvergence, cause: .refused(.denseProvidersStillStale(["a", "b"]))))
                == "upgrade estate step dense-pooling-convergence failed: provider bases still at an earlier format: a, b. Run `mootx01 upgrade` to retry.")
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.modelPackagesInstall, cause: .refused(.modelPackagesUnavailable)))
                == "upgrade estate step model-packages-install failed: model package installation reported failure. Run `mootx01 upgrade` to retry.")
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.refreshManifest,
                    cause: .refused(.declarationRepairFailed("the plaintext declaration is still present after its removal"))))
                == "upgrade estate step refresh-manifest failed: the plaintext declaration is still present after its removal. Run `mootx01 upgrade` to retry.")
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.refreshManifest,
                    cause: .refused(.postureRefused(.encryptedDeclaredOnTransientEstate))))
                == "upgrade estate step refresh-manifest failed: the estate's manifest declares an encrypted estate, "
                + "but the estate is transient: a transient estate carries no key and is never encrypted. "
                + "Nothing was created or written: open it as a registered estate.")
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.preferenceTableMigration,
                    cause: .refused(.estateNeedsUpgrade(name: "beta", cause: "its format is old"))))
                == "upgrade estate step preference-table-migration failed: estate beta needs upgrade: its format is old; run mootx01 upgrade")
    }

    @Test("the identity backfill line reports each count or nothing to backfill")
    func theIdentityBackfillLineReportsEachCountOrNothingToBackfill() {
        var report = KGFactIdentityBackfillReport()
        #expect(UpgradeCommand.kgFactIdentityBackfillLine(report) == "  ✓ kg_facts identity columns: nothing to backfill")
        report.scanned = 28
        report.localDrawerIDs = 4
        report.inheritanceApplied = 3
        report.hostIdentities = 7
        report.foreignPalaceKeys = 6
        report.tripleIDs = 9
        report.unclassified = 2
        #expect(UpgradeCommand.kgFactIdentityBackfillLine(report)
                == "  ✓ kg_facts identity backfill: 28 scanned — addedBy 7, foreignSourceKey 6, foreignRecordID 9, local anchors kept 4 (sensitivity inherited 3), unclassified 2")
    }

    /// S-513: a non-empty SQLite file with no tables is refused with the contract's text, the
    /// Rust port's `StepRefusal::NotAnEstate` bytes (`not_an_estate_refusal_displays_contract_text`).
    /// A rerun meets the same file, so the typed failure carries no retry advice.
    @Test("the not-an-estate refusal renders the contract text with no retry advice")
    func notAnEstateRefusalDisplaysContractText() {
        let text = "refused: this database is not empty but holds no tables, so it is not a mootx01 estate; nothing was changed"
        #expect(UpgradeCommand.StepRefusal.notAnEstate.rendered == text)
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.schema, cause: .refused(.notAnEstate)))
                == "upgrade estate step schema failed: \(text)")
    }

    @Test(arguments: [
        (.flatLayoutKeyConflict(destination: URL(fileURLWithPath: "/c/estate.sqlite")),
         "upgrade estate step flat-layout-adoption failed: the key held for /c/estate.sqlite cannot be shown to be this estate's; the flat estate was not moved"),
        (.flatLayoutConflict(flat: URL(fileURLWithPath: "/f/estate.sqlite"), catalog: URL(fileURLWithPath: "/c/estate.sqlite"),
                             reason: .unreadable("no header")),
         "upgrade estate step flat-layout-adoption failed: two default estates found and nothing was changed.\n    flat:    /f/estate.sqlite\n    catalog: /c/estate.sqlite\n    the catalog estate could not be read: no header.\n    Move or remove one of them, then run the command again. Run `mootx01 upgrade` to retry."),
        (.defaultEstateMissing,
         "upgrade estate step flat-layout-adoption failed: the catalog names no default estate; nothing was changed. Run `mootx01 upgrade` to retry."),
    ] as [(UpgradeCommand.StepRefusal, String)])
    func aFlatLayoutRefusalRendersAsItsSentence(_ refusal: UpgradeCommand.StepRefusal, expected: String) {
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.flatLayoutAdoption, cause: .refused(refusal))) == expected)
    }
}
}
