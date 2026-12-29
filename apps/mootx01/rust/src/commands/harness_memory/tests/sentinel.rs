// codechi:test zit
//! Tests: The CLAUDE.md governance sentinel block.

use super::super::*;

// ── CLAUDE.md sentinel ────────────────────────────────────────────────────

#[test]
fn sentinel_install_adds_block() {
    let base = "# Existing content\n\nSome text.\n";
    let updated = install_sentinel(base);
    assert!(updated.contains(SENTINEL_BEGIN));
    assert!(updated.contains(SENTINEL_END));
    assert!(updated.contains("Existing content"));
}

#[test]
fn sentinel_install_is_idempotent() {
    let base = "";
    let once = install_sentinel(base);
    let twice = install_sentinel(&once);
    assert_eq!(once, twice);
}

#[test]
fn sentinel_remove_extracts_block() {
    let base = "# Header\n\nExisting.\n";
    let installed = install_sentinel(base);
    let removed = remove_sentinel(&installed);
    assert!(!removed.contains(SENTINEL_BEGIN));
    assert!(!removed.contains(SENTINEL_END));
    assert!(removed.contains("Header"));
    assert!(removed.contains("Existing."));
}

#[test]
fn sentinel_remove_on_absent_is_noop() {
    let base = "# Just a normal CLAUDE.md\n";
    let removed = remove_sentinel(base);
    assert_eq!(removed, base);
}

#[test]
fn has_sentinel_detection() {
    assert!(!has_sentinel("no sentinel here"));
    assert!(has_sentinel(&install_sentinel("content")));
}

// ── Sentinel content is pinned ──

#[test]
fn sentinel_content_is_canonical_governance_text() {
    // Pins SENTINEL_CONTENT byte-for-byte. Any change to the canonical block
    // text must update this expected value in the same change.
    let expected = "\n\
# Memory Governance — MOOTx01 Harness Memory Mode\n\
\n\
File memories with `moot_file_memory` (location: `harness/<project>/<name>`) and recall\n\
them with `moot_memory_search` / `moot_recall_*`. Do NOT write markdown files to\n\
`~/.claude/projects/*/memory/` — those writes are intercepted and routed to the estate.\n\
\n\
The estate provides semantic recall, temporal grading, contradiction hunting, and\n\
cross-session linking that the flat project-memory directory never had.\n";
    assert_eq!(
        SENTINEL_CONTENT, expected,
        "SENTINEL_CONTENT diverged from Swift canonical; update both ports simultaneously"
    );
}
