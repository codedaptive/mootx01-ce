//! ObsidianAdapter tests that read and write real temp vault directories: frontmatter,
//! wikilink and tag parsing from files, round trips in both link modes, the skipped
//! `index.md` / `log.md`, emitted folder indexes, and refusal of symlinked notes and output
//! paths. The tests live in the submodules below. The parser and renderer tests that touch
//! no files are the library's own `obsidian_adapter` unit tests.

mod support;
mod to_ir;
mod round_trip;
mod from_ir;
