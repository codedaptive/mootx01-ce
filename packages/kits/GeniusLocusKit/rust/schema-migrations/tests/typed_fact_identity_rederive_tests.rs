//! The typed fact identity re-derivation upgrade pass: on a
//! fixture Rust estate, a source whose current typed fact result was filed
//! under the retired `qualified-exclusions-v3` revision loses bit 28 and so
//! owes extraction again; a source already current, a settled rejected source
//! and a result for older content keep their bits; nothing else is written,
//! and a second pass is a no-op. Rust only: Swift never filed the retired
//! revision.

mod pass;
mod re_derive;
mod support;
