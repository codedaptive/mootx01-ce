// codechi:test rit
//! Tests: Restore front-matter inject and strip.

use super::super::*;
use super::support::*;

// ── Front matter: the restore id header ──────────────────────────────────

#[test]
fn front_matter_inject_and_strip_are_byte_inverses() {
    // Vector 1: a real memory file with a metadata: mapping. The id goes
    // right after `metadata:`; the round trip is exact.
    let injected = front_matter_inject(SHAPE1_BODY, "abc");
    let lines: Vec<&str> = injected.lines().collect();
    assert_eq!(lines.iter().filter(|l| **l == "---").count(), 2, "exactly one front-matter document");
    let meta = lines.iter().position(|l| *l == "metadata:").expect("metadata: kept");
    assert_eq!(lines[meta + 1], "  moot_memory_id: abc", "id line sits right after metadata:");
    let keys: Vec<&str> = lines[1..lines.len() - 2].iter().map(|l| l.split(':').next().unwrap()).collect();
    assert_eq!(keys, ["name", "description", "metadata", "  moot_memory_id", "  node_type", "  type", "  originSessionId"]);
    assert_eq!(front_matter_strip(&injected), (Some("abc".to_string()), SHAPE1_BODY.to_string()));

    // Vector 2: a block without metadata: gains the mapping before the fence.
    let v2 = "---\nname: x\n---\nbody\n";
    let injected = front_matter_inject(v2, "abc");
    assert_eq!(injected, "---\nname: x\nmetadata:\n  moot_memory_id: abc\n---\nbody\n");
    assert_eq!(front_matter_strip(&injected), (Some("abc".to_string()), v2.to_string()));

    // Vector 3: no block (MEMORY.md) gains the three-line header.
    let v3 = "# Memory Index\n";
    let injected = front_matter_inject(v3, "abc");
    assert_eq!(injected, "---\nmetadata:\n  moot_memory_id: abc\n---\n# Memory Index\n");
    assert_eq!(front_matter_strip(&injected), (Some("abc".to_string()), v3.to_string()));

    // No id line: nothing to strip, content unchanged.
    assert_eq!(front_matter_strip(SHAPE1_BODY), (None, SHAPE1_BODY.to_string()));
    assert_eq!(front_matter_strip(v2), (None, v2.to_string()));
    assert_eq!(front_matter_strip(v3), (None, v3.to_string()));
}

#[test]
fn front_matter_field_round_trip_leaves_memory_id_line_in_place() {
    // A second key on the corpus-shaped body: the new line sits right after
    // `metadata:`, ahead of the id line; stripping it gives back the exact
    // bytes and never disturbs `moot_memory_id`.
    let with_id = front_matter_inject(SHAPE1_BODY, "abc");
    let both = front_matter_inject_field(&with_id, FRONT_MATTER_GENERATED_INDEX_KEY, "true");
    let lines: Vec<&str> = both.lines().collect();
    let meta = lines.iter().position(|l| *l == "metadata:").expect("metadata: kept");
    assert_eq!(lines[meta + 1], "  moot_generated_index: true");
    assert_eq!(lines[meta + 2], "  moot_memory_id: abc");
    assert_eq!(lines.iter().filter(|l| **l == "---").count(), 2, "exactly one front-matter document");

    assert_eq!(
        front_matter_strip_field(&both, FRONT_MATTER_GENERATED_INDEX_KEY),
        (Some("true".to_string()), with_id.clone())
    );
    // Stripping the id instead leaves the generated-index line behind.
    assert_eq!(
        front_matter_strip(&both),
        (Some("abc".to_string()), front_matter_inject_field(SHAPE1_BODY, FRONT_MATTER_GENERATED_INDEX_KEY, "true"))
    );
    // A key that is absent strips nothing.
    assert_eq!(
        front_matter_strip_field(&with_id, FRONT_MATTER_GENERATED_INDEX_KEY),
        (None, with_id.clone())
    );
}
