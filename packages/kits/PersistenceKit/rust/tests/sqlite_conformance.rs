// Runs the backend-agnostic conformance suite against the SQLite backend.
// Each factory() call opens a fresh temp-file database.

mod support;

mod audit;
mod introspection;
mod migrate;
mod nesting;
mod suite;
