use super::*;

/// Regenerate a minimal MEMORY.md index for projects that received restored
/// files, UNLESS a MEMORY.md was already restored verbatim from the estate
/// (in which case it was handled by the main restore loop).
///
/// The index is `# Memory Index\n\n` followed by one `- [<f>](<f>)\n` line
/// per restored non-MEMORY.md file in byte order, wrapped in a front-matter
/// block carrying `moot_generated_index: true`. That marker is how
/// `ingest_project` tells a regenerated index (discard, never file) from a
/// captured or authored one. Exact bytes for `a.md` and `b.md`:
/// `---\nmetadata:\n  moot_generated_index: true\n---\n# Memory Index\n\n- [a.md](a.md)\n- [b.md](b.md)\n`.
///
/// `restored_locations` is a vec of bare estate location strings (the form
/// returned by `estate_list`, e.g. `harness-import/<slug>/<file>`).
pub(super) fn regenerate_memory_index(claude_dir: &Path, restored_locations: &[String]) {
    // Collect all (slug, filename) pairs where filename != MEMORY.md.
    use std::collections::HashMap;
    let mut by_slug: HashMap<String, Vec<String>> = HashMap::new();
    for loc in restored_locations {
        if let Some((slug, filename)) = parse_restore_location(loc) {
            if filename != "MEMORY.md" {
                by_slug.entry(slug).or_default().push(filename);
            }
        }
    }

    for (slug, files) in &by_slug {
        let memory_dir = project_memory_dir(claude_dir, slug);
        let index = memory_dir.join("MEMORY.md");
        // Only write the index if no MEMORY.md was restored verbatim already.
        if !index.exists() {
            let mut body = "# Memory Index\n\n".to_string();
            let mut sorted = files.clone();
            sorted.sort();
            for f in &sorted {
                body.push_str(&format!("- [{f}]({f})\n"));
            }
            // The body has no front matter, so the marker becomes a three-line
            // header ahead of it.
            let content = front_matter_inject_field(&body, FRONT_MATTER_GENERATED_INDEX_KEY, "true");
            fs::write(&index, content.as_bytes()).ok();
        }
    }
}
