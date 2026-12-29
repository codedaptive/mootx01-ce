//! ObsidianAdapter — Obsidian-flavoured Markdown ⇄ `NoteIR`, and a superset
//! of Google's Open Knowledge Format (OKF) v0.1 in default mode.
//!
//! One `.md` file is one `NoteIR`. The adapter handles:
//!
//! - **YAML frontmatter** (`--- … ---` at the top of the file) → the
//!   `frontmatter` map. A flat `key: value` reader; nested YAML is not an
//!   Obsidian frontmatter idiom and is out of scope.
//! - **Wikilinks** `[[Target]]` / `[[Target|Alias]]` → `links` (pure-Obsidian
//!   mode); standard Markdown links `[alias](path.md)` → `links` (OKF mode).
//! - **Tags** `#tag` (inline, not the `# heading` form) → `tags`.
//! - **Folder path** → `original_path` and `stable_source_key`.
//! - **index.md** is emitted in OKF mode; `index.md` and `log.md` are skipped
//!   on read.
//!
//! ## OKF compatibility (default mode: `pure_obsidian_links = false`)
//!
//! By default the adapter emits OKF v0.1-compatible output that is ALSO
//! readable by Obsidian:
//!
//! - A `type:` frontmatter key (OKF's only required field), derived from
//!   `NoteIR.kind`: `"note"→"Note"`, `"fact"→"Fact"`, `"journal"→"Journal"`,
//!   else the kind string with the first character uppercased.
//! - Relationship links rendered as standard markdown `[alias](relpath.md)`.
//! - A `tags: [a, b, c]` frontmatter key in addition to inline `#tag` tokens.
//! - One `index.md` per folder (OKF progressive-disclosure navigation).
//!   `index.md` and `log.md` are skipped on read.
//!
//! ## Pure-Obsidian mode (`pure_obsidian_links = true`)
//!
//! Emits `[[Target]]` / `[[Target|Alias]]` wikilinks (legacy behaviour).
//! `type:` and frontmatter `tags:` are still emitted in both modes.
//!
//! ## Round-trip contract
//!
//! Partial round-trip for the fields each flavour represents: core fields
//! (body, links, tags, stable key) survive. Raw link encoding may change
//! between OKF and pure-Obsidian mode; `type:` is not re-parsed into `kind`.
//!
//! Hidden files and directories are skipped on read.

mod adapter;
mod contained_vault_path;
mod decode_yaml_double_quoted;
mod default_impl;
mod last_path_component;
mod okf_type;
mod parent_folder;
mod parse_all_links;
mod parse_standard_md_links;
mod parse_tags;
mod parse_wiki_links;
mod render;
mod resolve_standard_md_link;
mod split_frontmatter;
mod vault_adapter_impl;
mod write_contained_file;
mod yaml_scalar_quote;

pub use adapter::ObsidianAdapter;
pub use render::render;
pub use split_frontmatter::split_frontmatter;
pub(crate) use contained_vault_path::contained_vault_path;
pub(crate) use decode_yaml_double_quoted::decode_yaml_double_quoted;
pub(crate) use last_path_component::last_path_component;
pub(crate) use okf_type::okf_type;
pub(crate) use parent_folder::parent_folder;
pub(crate) use parse_all_links::parse_all_links;
pub(crate) use parse_standard_md_links::parse_standard_md_links;
pub(crate) use parse_tags::parse_tags;
pub(crate) use parse_wiki_links::parse_wiki_links;
pub(crate) use write_contained_file::write_contained_file;
pub(crate) use yaml_scalar_quote::yaml_scalar_quote;

// MARK: - Tests

#[cfg(test)]
mod tests;
