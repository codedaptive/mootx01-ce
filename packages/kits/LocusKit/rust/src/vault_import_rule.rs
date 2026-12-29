//! The vault-import rule (LOCUSKIT_SPEC § operationalBitmap bit 30, *The
//! vault-import rule*): the one predicate that says a
//! drawer was captured by vault import, whether or not it carries the
//! vault-class mark (operational bit 30). A drawer matches when its operational
//! capture channel (bits 0-5) is `ImportedFile` and its `addedBy` is not one of
//! the other two importers' fixed actors ([`OTHER_IMPORTERS`]).
//!
//! Why a deny-list and not the vault's own actor: the JSON import, the palace
//! import and vault import are the writers of the `ImportedFile` channel, and
//! vault import's actor is not fixed (a note's frontmatter `addedBy` replaces
//! `vaultkit-import`). So the rule names the two importers that are not vault import
//! and errs toward matching: a drawer it matches wrongly only keeps its text on the
//! device. An unknown actor (`None`) is not one of the two, so it matches.
//!
//! It lives in LocusKit, not VaultKit, because GeniusLocusKit cannot depend on
//! VaultKit and every user needs the same function:
//! - vault-kit's `json_import_bridge::import_defaults::ADDED_BY` and
//!   `palace_bridge::added_by::ADDED_BY`
//!   are [`JSON_IMPORTER_ACTOR`] and [`PALACE_IMPORTER_ACTOR`], so the deny-list
//!   and the importers' actors cannot drift apart;
//! - the `mootx01 upgrade` vault-class step (`vault_kit::vault_class_marker`)
//!   marks the drawers it matches;
//! - the Jev judge's gate (genius-locus-kit `source_access`) refuses a drawer
//!   that matches it, marked or not;
//! - the inbound sync seam ([`crate::inbound_sync`]) sets bit 30 on an inbound
//!   drawer that matches it (incoming or as stored) and lacks the mark;
//! - through [`is_vault_sourced`]: genius-locus-kit's consolidation builders,
//!   the derived-drawer floor (`consolidate_transactionally`,
//!   `fold_in_transactionally`) and gated operational writes
//!   (`mutate_operational`).
//!
//! Bit 30 written at capture is the going-forward contract; the rule exists for
//! rows written before the mark or without it (an older peer, an estate the
//! upgrade step has not reached, a PostgreSQL estate). It is not a pattern for
//! new properties: a new privacy property is a bit written at capture.
//!
//! `CaptureChannel::ImportedFile` is reserved for the three VaultKit importers.
//! A new writer of that channel adds its fixed actor to [`OTHER_IMPORTERS`] in
//! the same change or uses another channel; otherwise its drawers become
//! vault-class for good (the inbound seam adds bit 30 and nothing clears it).

mod drawer_vault_import_rule;
mod importer_actors;
mod is_vault_sourced;
mod matches;
#[cfg(test)]
mod tests;

pub use self::importer_actors::{JSON_IMPORTER_ACTOR, OTHER_IMPORTERS, PALACE_IMPORTER_ACTOR};
pub use self::is_vault_sourced::is_vault_sourced;
pub use self::matches::matches;
