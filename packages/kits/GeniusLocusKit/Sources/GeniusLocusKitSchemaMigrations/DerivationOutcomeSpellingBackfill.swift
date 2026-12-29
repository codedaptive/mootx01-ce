import Foundation
import GeniusLocusKit
import PersistenceKit

/// Rewrites every stored derivation outcome to the shared spelling:
/// `DerivationOutcome`'s raw value (`complete_with_results`, `complete_empty`,
/// `filtered_negative`, `partial`, `rejected`, `failed`, `unsupported`). A row
/// written in the camelCase spelling of `ShapedFactOutcome` (`completeEmpty`,
/// `completeWithResults`, `filteredNegative`) is read as the same outcome and
/// rewritten; no reader decodes that spelling, so until this pass such a row
/// is unreadable. Outcomes not listed in `rewrites` already match the stored spelling.
///
/// The pass writes only the `outcome` column of the rows it rewrites, through
/// the row store, so a synced row carries its rewritten spelling to peers.
/// Idempotent: a second pass rewrites nothing. An estate without the
/// derivation tables has nothing to do. Runs on every `mootx01 upgrade`, in
/// the rank backfill's step, directly after the rank backfill
/// (`DerivationQualityRankBackfill`).
public enum DerivationOutcomeSpellingBackfill {
    /// The camelCase spellings and the stored spelling each is rewritten to.
    public static let rewrites: [(from: String, to: DerivationOutcome)] = [
        ("completeWithResults", .completeWithResults),
        ("completeEmpty", .completeEmpty),
        ("filteredNegative", .filteredNegative),
    ]

    package static func run(storage: any Storage) async throws -> DerivationOutcomeSpellingReport {
        var report = DerivationOutcomeSpellingReport()
        guard try await storage.currentSchemaVersion(for: DerivationStore.schemaDeclaration.kitID) > 0 else { return report }
        for (from, to) in rewrites {
            for table in ["derivation_results", "derivation_acceptance"] {
                let rewritten = try await storage.rowStore.update(table: table, values: ["outcome": .text(to.rawValue)],
                    where: .eq(Column(table: table, name: "outcome"), .text(from)))
                if table == "derivation_results" { report.results += rewritten } else { report.acceptances += rewritten }
            }
        }
        return report
    }
}
