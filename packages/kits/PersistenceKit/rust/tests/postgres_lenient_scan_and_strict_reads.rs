//! PostgreSQL, live: the lenient scan skips only the unreadable row, and the
//! blob, key, audit and schema-version reads raise `CorruptStoredValue` on a
//! value they cannot read instead of panicking (PERSISTENCEKIT_SPEC § lenient
//! scan, I-3a). A projected read, strict or lenient, decodes only the columns
//! it names (I-3b), so an unreadable value in an unnamed column is never
//! reached, and an empty projection is a full read.
//!
//! An unreadable value is made with static, test-owned SQL in the estate
//! schema (`ESTATE_SCHEMA_NAME`) of a database each case creates for itself: a 2-byte fingerprint (refused per row), or a column
//! retyped so the driver cannot decode it as the type the read asks for.
//!
//! The `COUNT(*)` reads have no live case: the server types a count as
//! BIGINT, so no stored value can make one unreadable. Their reads go through
//! the same `read_cell` as the cases here.
//!
//! Runs only when PERSISTENCEKIT_PG_URL names a scratch server; without it
//! each case records a skip and passes, or fails when POSTGRES_TEST_REQUIRED
//! is "1" (`common::pg_base_url`).

mod support;

mod audit_reads;
mod lenient_scan;
mod projection;
