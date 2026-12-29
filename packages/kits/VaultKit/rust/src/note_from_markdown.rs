//! `note_from_markdown`: one vault Markdown file's text as a `NoteIR`.

use crate::note_ir::{Block, NoteIR, OccurredAt};
use crate::obsidian_adapter::{parse_all_links, parse_tags, split_frontmatter};
use crate::parse_hyphenated_uuid::parse_hyphenated_uuid;

/// The note `ObsidianAdapter` reads from the file at the vault-relative path
/// `relative_path` (forward slashes, `.md` extension) whose text is `raw`.
///
/// The stable key is the path without `.md`; the original path is its folder
/// (empty at the vault root). The frontmatter is split off, and the body is
/// scanned for wikilinks, standard Markdown links and inline tags.
pub(crate) fn note_from_markdown(relative_path: &str, raw: &str) -> NoteIR {
    let stable_key = relative_path.strip_suffix(".md").unwrap_or(relative_path).to_owned();
    // Folder portion only (the note's directory inside the vault).
    let folder = std::path::Path::new(relative_path)
        .parent()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();

    let (frontmatter, body) = split_frontmatter(raw);
    // Parse both wikilinks and standard-md links for unified round-trip.
    let links = parse_all_links(&body);
    let tags = parse_tags(&body);
    // Origin date rides frontmatter (`created:` preferred, `date:` as
    // the fallback Obsidian key).
    let origin_date = frontmatter
        .get("created")
        .or_else(|| frontmatter.get("date"))
        .map(|s| OccurredAt::new(s.clone()));
    // moot_id: the stable substrate lineage UUID. When present, the
    // re-import identity uses this UUID rather than the FNV hash of
    // the stable_source_key — making the note rename-safe. Only the
    // hyphenated UUID form is read, as Swift's UUID(uuidString:)
    // (S-567); any other spelling leaves the note without one.
    let moot_id = frontmatter.get("moot_id").and_then(|s| parse_hyphenated_uuid(s));

    NoteIR::with_moot_id(
        stable_key,
        vec![Block::markdown(body)],
        frontmatter,
        links,
        tags,
        folder,
        origin_date,
        None,
        moot_id,
    )
}
