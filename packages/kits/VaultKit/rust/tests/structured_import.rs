//! Structured-import tests.
//!
//! A structured vault document carrying
//! facts + scope + multi-level pathComponents must import with EVERY
//! structural element present and queryable afterward:
//!
//!   - `facts` land as KG facts (queryable via `recall_kg_facts`).
//!   - `scope` entries land as KG facts keyed `"scope:<key>"`.
//!   - `path_components.len() > 1` produces the full joined room path,
//!     not just the leaf.
//!
//! Corrupt/unmappable structure must error loudly; the note must NOT be
//! silently dropped (fail-loud discipline).

mod filed_at;
mod kg_facts;
mod room_paths;
mod support;
mod tags_and_kind;
