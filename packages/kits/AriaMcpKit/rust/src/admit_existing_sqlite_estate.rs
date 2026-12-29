//! One item per file under `admit_existing_sqlite_estate/`; this file declares
//! them and re-exports each at its `crate::admit_existing_sqlite_estate::` path.

mod admit_existing_sqlite_estate_fn;
mod estate_format_refusal;
#[cfg(test)]
mod estate_format_refusal_tests;
mod not_an_estate_reason;

pub(crate) use admit_existing_sqlite_estate_fn::admit_existing_sqlite_estate;
pub(crate) use estate_format_refusal::estate_format_refusal;
pub(crate) use not_an_estate_reason::NOT_AN_ESTATE_REASON;
