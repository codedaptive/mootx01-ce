//! The one SQL quoter (SPEC I-21a).
//!
//! Every backend's text literal (the literal predicate rendering and the
//! SQLite and PostgreSQL text column defaults) goes through
//! `quote_string_literal`. Both functions are public so crates above
//! PersistenceKit that write their own SQL quote through them rather than
//! carrying a copy. Output follows SPEC I-21a; the I-21a shared vector set
//! pins the bytes.
//!
//! The doubling walks `char`s, which are Unicode scalars: a quote followed by
//! a combining mark (`'` + U+0301) is still a `'` char and is doubled. SQLite
//! and PostgreSQL tokenize bytes, so a quote left single would close the
//! literal early. Quoting makes any text safe to embed; it does not validate
//! it. A name that must also be a well-formed column name goes through
//! `validate_sql_identifier` (SPEC I-21) as well.

mod quote_identifier;
mod quote_string_literal;
mod wrap_doubling;

pub use quote_identifier::quote_identifier;
pub use quote_string_literal::quote_string_literal;
