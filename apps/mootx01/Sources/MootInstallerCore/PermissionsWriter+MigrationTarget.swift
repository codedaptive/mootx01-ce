// PermissionsWriter+MigrationTarget.swift
//
// The one rule `migrateTiers` applies to an existing entry of ours.

extension PermissionsWriter {
    /// The tier `migrateTiers` moves an entry to, or nil when it stays.
    /// Only an `ask` entry moves, and only when `classified` differs: an
    /// `allow` grant is never tightened and a `deny` never loosened by a
    /// migration, since the user's or an earlier install's placement
    /// outranks a later default.
    static func migrationTarget(current: Tier, classified: Tier) -> Tier? {
        current == .ask && classified != .ask ? classified : nil
    }
}
