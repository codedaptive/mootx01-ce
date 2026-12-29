// MARK: - Import default

// The default actor, mirroring VaultBridge / PalaceBridge defaults. It is
// LocusKit's vault-import rule deny-list entry, so the rule and this
// importer cannot drift apart.
pub(super) const ADDED_BY: &str = locus_kit::vault_import_rule::JSON_IMPORTER_ACTOR;
