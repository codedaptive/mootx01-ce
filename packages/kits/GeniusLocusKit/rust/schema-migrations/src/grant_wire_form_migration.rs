//! Offline 1.16→1.17, the grant wire-form hop: rewrites every row of
//! the grants table whose `scope_json` or `lifetime_json` holds a pre-1.17
//! form into the type-tagged form both ports now write and read, then stamps
//! 1.17 last, so an interrupted run retries the same idempotent pass. The
//! conversions are pinned by the `legacy` cases of
//! `Tests/Conformance/grant_wire_form_vectors.json`.
//!
//! The two legacy forms:
//! - Swift's synthesized `Codable`: `{"wing":{"_0":"…"}}`,
//!   `{"latticeSubtree":{"udcCode":"…"}}`, `{"singleRow":{"_0":"<UUID>"}}`,
//!   `{"until":{"_0":<reference-date seconds>}}`, `{"permanent":{}}`, …
//! - this port's type-tagged form, which differs from the new form only in the
//!   `until` deadline: a number of Unix seconds instead of ISO-8601 text.
//!
//! Signatures: the conversion changes no signed instant, so a grant that
//! verified before the hop verifies after it, and nothing is re-signed. The
//! signing token is built from the decoded values (SPEC I-9c), never from the JSON
//! text, and every instant a grant is issued with is already the millisecond
//! the store keeps (`Grant::stored_instant`). A legacy deadline is taken to its
//! millisecond by its writer's own rounding (Swift's codec rule for
//! reference-date seconds, `epoch_millis_from_secs` for Unix seconds), which
//! returns a whole-millisecond instant unchanged, so the decoded deadline and
//! its token are the ones the issuer signed. A deadline its issuer did not take
//! to the millisecond (a grant written by hand, not through `issue_grant`)
//! moves to the nearest millisecond: its signed token no longer matches, so
//! federation refuses the grant (`InvalidGrantSignature`). Access is never
//! widened.
//!
//! A row the hop cannot convert (a column in neither form, or a legacy-shaped
//! column whose payload does not convert, such as a `singleRow` id that is no
//! UUID) is left untouched and reported by id in
//! `GrantWireFormMigrationReport::unreadable_ids`, so `mootx01 upgrade` can name
//! it; the read path refuses it.
//! Each rewrite is conditional on the row still holding the text that was read,
//! so a concurrent writer's row is never overwritten.

mod converted_lifetime;
mod converted_scope;
mod grant_wire_form_migration_error;
mod grant_wire_form_migration_report;
mod legacy_swift_case;
mod migrate_grant_wire_form;

pub use converted_lifetime::converted_lifetime;
pub use converted_scope::converted_scope;
pub use grant_wire_form_migration_error::GrantWireFormMigrationError;
pub use grant_wire_form_migration_report::GrantWireFormMigrationReport;
pub use migrate_grant_wire_form::migrate_grant_wire_form;
