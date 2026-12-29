//! commands/preference.rs — `mootx01 preference <list|get|set>`: the
//! user-owned estate preferences (`EstatePreferenceKey`), each a row of the
//! estate preferences table holding a plain string; and the fact chain's four rows of
//! the estate preferences table (`fact_extraction.judge` on|off,
//! `fact_extraction.threshold_mode` bins|curves, `fact_extraction.receipt_bypass`
//! on|off, `fact_extraction.extractor_unit` gpu|neural_engine), read as `default`
//! when unset (the receipt bypass is then off, the extractor unit gpu);
//! and the per-kind quality levels (`fact_extraction.level.<kind>`
//! 95|90|85|80|75, one per fact kind), read as 90 when unset.
//!
//!   preference list [--db <value>]                         every key with its value, in `ALL` order
//!   preference get <key> [--db <value>]                    one key's value
//!   preference set <key> <value> [--db <value>]            write a value, print the read-back
//!
//! Values: on, off for the switches; fact_extractor takes nuextract or apple; a
//! quality level takes 95, 90, 85, 80 or 75.
//! A key that has never been set reads as its default (on; off for
//! fact_extraction and the chest switches; nuextract for fact_extractor). A `set` of a switch takes effect without a daemon restart:
//! each reader (daemon, duty, recall route) consults its key at fire time, so
//! the next fire after the write sees the new value. The fact_extraction rows
//! (the three chain rows and the quality levels) are read when the daemon builds
//! its fact extractor (at start, and at each off-to-on edge of fact_extraction).
//!
//! The estate is opened for one operation the same way `mootx01 upgrade`
//! opens it: the catalog names the estate (`--db` or the active record), a
//! `SqliteDrawerStore` on its database path becomes the coordinator's store,
//! and the coordinator is dropped when the command returns.
//!
//! Index: the command, the estate resolution and open `facts` shares, and the
//! helpers behind them live beside it in `preference/`.

mod apply;
mod estate_path;
mod fact_extraction_key;
mod open_estate;
mod open_estate_type;
mod operation;
mod parse_switch;
mod preference_keys;
mod preference_table_keys;
mod provisioned_estate;
mod quality_levels;
mod read_switch;
mod run;
mod switch_line;
mod table_rows;
mod validate;

pub(crate) use estate_path::estate_path;
pub(crate) use open_estate::open_estate;
pub(crate) use open_estate_type::OpenEstate;
pub(crate) use preference_table_keys::PREFERENCE_TABLE_KEYS;
pub(crate) use provisioned_estate::ProvisionedEstate;
pub use run::run;

#[cfg(test)]
mod tests;
