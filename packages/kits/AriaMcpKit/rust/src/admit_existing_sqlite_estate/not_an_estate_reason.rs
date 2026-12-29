//! `NOT_AN_ESTATE_REASON`: the refusal text for a database with no schema ledger.

/// Why a database with no PersistenceKit schema ledger is refused: creating
/// an estate over it would write into someone else's data. The text is
/// Swift's `CreationRefusal.notAnEstate` description, shared by the SQLite and
/// PostgreSQL refusals.
pub(crate) const NOT_AN_ESTATE_REASON: &str =
    "the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it";
