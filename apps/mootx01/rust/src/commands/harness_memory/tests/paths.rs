// codechi:test zit
//! Tests: Harness and restore path parsing and memory kind.

use super::super::*;

// ── Path analysis (for hook-capture) ─────────────────────────────────────

#[test]
fn is_harness_memory_path_matches_standard_shape() {
    assert!(is_harness_memory_path(
        "/home/alice/.claude/projects/-home-alice-code-myapp/memory/MEMORY.md"
    ));
    assert!(is_harness_memory_path(
        "/Users/carol/.claude/projects/-Users-carol-devlop-mootx01/memory/notes.md"
    ));
}

#[test]
fn is_harness_memory_path_rejects_non_memory_paths() {
    assert!(!is_harness_memory_path("/home/alice/.claude/CLAUDE.md"));
    assert!(!is_harness_memory_path("/tmp/memory/file.md"));
    // "memory" must be the second segment after the slug, not elsewhere.
    assert!(!is_harness_memory_path(
        "/home/alice/.claude/projects/slug/docs/memory/file.md"
    ));
}

#[test]
fn is_harness_memory_path_handles_windows_separators() {
    assert!(is_harness_memory_path(
        r"C:\Users\alice\.claude\projects\slug\memory\MEMORY.md"
    ));
}

#[test]
fn parse_harness_path_extracts_slug_and_filename() {
    let result = parse_harness_path(
        "/home/alice/.claude/projects/-home-alice-myapp/memory/notes.md",
    );
    assert_eq!(result, Some(("-home-alice-myapp".to_string(), "notes.md".to_string())));
}

#[test]
fn parse_harness_path_rejects_hidden_files() {
    let result = parse_harness_path(
        "/home/alice/.claude/projects/slug/memory/.hidden",
    );
    assert!(result.is_none());
}

#[test]
fn parse_harness_path_rejects_traversal() {
    let result = parse_harness_path(
        "/home/alice/.claude/projects/slug/memory/../../../etc/passwd",
    );
    assert!(result.is_none());
}

// ── Slug traversal tests ─────────────────────────────────────────────────

// parse_harness_path — the slug is the segment between .claude/projects/ and
// /memory/. All three traversal guard conditions must reject at the slug level.

#[test]
fn parse_harness_path_rejects_dotdot_slug() {
    // slug = ".." → contains ".."
    let r = parse_harness_path("/home/bob/.claude/projects/../memory/file.md");
    assert!(r.is_none(), "slug '..' must be rejected");
}

#[test]
fn parse_harness_path_rejects_dotfile_slug() {
    // slug = ".evil" → starts_with('.')
    let r = parse_harness_path("/home/bob/.claude/projects/.evil/memory/file.md");
    assert!(r.is_none(), "slug starting with '.' must be rejected");
}

#[test]
fn parse_harness_path_rejects_slash_in_slug() {
    // The slug guard rejects ".." anywhere in the slug, including inside it.
    let r = parse_harness_path("/home/bob/.claude/projects/a..b/memory/file.md");
    // "a..b" contains ".." → rejected.
    assert!(r.is_none(), "slug with '..' inside must be rejected");
}

// parse_restore_location — same slug guard on the estate location string
// returned by estate_list.

#[test]
fn parse_restore_location_rejects_dotdot_slug_bare() {
    // Bare location from estate_list: harness-import/../etc/passwd
    let r = parse_restore_location("harness-import/../etc/passwd");
    assert!(r.is_none(), "bare location with '..' slug must be rejected");
}

#[test]
fn parse_restore_location_rejects_dotfile_slug_bare() {
    // Bare location from estate_list: harness/.evil/file.md
    let r = parse_restore_location("harness/.evil/file.md");
    assert!(r.is_none(), "bare location with dotfile slug must be rejected");
}

#[test]
fn parse_restore_location_rejects_windows_absolute_and_unc_filenames() {
    for location in [
        r"harness/x/C:\Users\Alice\Startup\evil.cmd",
        r"harness/x/\\server\share\evil.cmd",
        r"harness/x/subdir\evil.cmd",
        "harness/x/C:evil.cmd",
        r"harness/a\b/f.md",
        "harness/C:/f.md",
        "harness/x/x.md:stream",
        "harness/a:b/f.md",
    ] {
        assert_eq!(parse_restore_location(location), None, "accepted {location}");
    }
    assert_eq!(parse_restore_location("harness/x/MEMORY.md"),
        Some(("x".into(), "MEMORY.md".into())));
}

// ── memory_kind is case-insensitive ───────────────────────────────────────

#[test]
fn memory_kind_is_case_insensitive() {
    assert_eq!(memory_kind("MEMORY.md"), "list");
    assert_eq!(memory_kind("memory.md"), "list", "lowercase variant must return 'list'");
    assert_eq!(memory_kind("Memory.MD"), "list", "mixed case must return 'list'");
    assert_eq!(memory_kind("note.md"), "prose", "non-MEMORY.md must return 'prose'");
}
