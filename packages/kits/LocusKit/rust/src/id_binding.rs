//! The id lookup: how a LocusKit id is looked up against the TEXT column that
//! stores it (LOCUSKIT_SPEC § ID binding).
//!
//! The two ports write a UUID id in different letter cases: Rust writes the
//! lowercase `Uuid::to_string`, Swift the uppercase `uuidString`. Stored bytes
//! are never rewritten, and a node id is a typed `Uuid` in both ports' models,
//! so each port re-spells it when it writes a cross-reference
//! (`drawers.parent_node_id`, `nodes.parent_id`, `drawers.lineageID`). One
//! estate can therefore hold both spellings of one id, and a lookup asks for
//! both. Every value is a `TypedValue::Text`, so the predicate runs on SQLite,
//! PostgreSQL (no `text = uuid`) and in-memory alike.
//!
//! The spelling list is PersistenceKit's rule (`id_spellings_from_text`,
//! PERSISTENCEKIT_SPEC D-5): the text as given first, then, for UUID text, its
//! uppercase and lowercase forms, without repeats. A lookup therefore finds the
//! same rows whichever port wrote them, and Swift's `LocusID` and
//! `StoragePredicate.idEq` / `idIn` return the same spellings in the same order.

mod id_eq;
mod id_key;
mod id_spellings;
mod in_texts;
mod matching_rows;
mod preferred_row;
mod storage_id_text;
mod text_id_eq;
mod text_id_in;
mod text_id_spellings;
mod texts_id_spellings;
#[cfg(test)]
mod tests;

pub use self::id_eq::id_eq;
pub use self::id_key::id_key;
pub use self::id_spellings::id_spellings;
pub(crate) use self::in_texts::in_texts;
pub(crate) use self::matching_rows::matching_rows;
#[doc(hidden)]
pub use self::preferred_row::preferred_row;
#[doc(hidden)]
pub use self::storage_id_text::storage_id_text;
pub use self::text_id_eq::text_id_eq;
pub use self::text_id_in::text_id_in;
pub use self::text_id_spellings::text_id_spellings;
pub use self::texts_id_spellings::texts_id_spellings;
