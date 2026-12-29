import LocusKit

// Privacy fence: non-exportable content never crosses to the vault. The fence
// is enforced by passing VaultExportScope.exportable on every estate→vault call
// at the VaultBridge call site (VaultResidentService). This predicate only models
// the outcome.

/// Predicate: true iff the given exportability value blocks the drawer from
/// crossing to the vault. Matches the VaultExportScope.exportable fence:
/// only drawers with exportability == .public_ are eligible.
///
/// The fence is enforced at the VaultBridge export call (scope: .exportable).
/// This function is the readable statement of the same rule, used by the
/// service's import path to decide whether a write-back is needed, and in tests.
///
/// - Parameter exportability: The drawer's AdjectiveExportability value.
/// - Returns: true iff the drawer is blocked from vault export.
public func isVaultFenced(exportability: AdjectiveExportability) -> Bool {
    exportability != .public_
}
