/// `addedBy` tag on all PalaceBridge-imported rows: LocusKit's vault-import
/// rule deny-list entry, so the rule and this importer cannot drift apart.
pub(super) const ADDED_BY: &str = locus_kit::vault_import_rule::PALACE_IMPORTER_ACTOR;
