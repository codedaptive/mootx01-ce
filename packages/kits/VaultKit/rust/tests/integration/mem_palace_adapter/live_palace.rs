//! The live host palace, when present, imports with at least the expected store counts.

use std::collections::HashMap;
use std::path::PathBuf;

use vault_kit::{MemPalaceChromaAdapter, VaultAdapter};

// MARK: - Real-palace integration (guarded)

// Reads the live host palace (at least 39,777 drawer rows are asserted); a smaller
// fixture cannot check these live store counts. If HOME is unset or the palace database is
// absent, it prints a SKIPPED line and returns without asserting (libtest still reports it
// as passed). 16.5 s alone, 2026-11-05.
#[test]
fn real_mempalace_imports_with_the_expected_store_counts() {
    let Some(home) = std::env::var_os("HOME") else {
        eprintln!("SKIPPED real_mempalace_imports_with_the_expected_store_counts: HOME is unset");
        return;
    };
    let root = PathBuf::from(home).join(".mempalace");
    // Skip the import when the expected database path is absent.
    if !root.join("palace/chroma.sqlite3").exists() {
        eprintln!(
            "SKIPPED real_mempalace_imports_with_the_expected_store_counts: no live palace at {}",
            root.join("palace/chroma.sqlite3").display()
        );
        return;
    }

    let notes = MemPalaceChromaAdapter::new()
        .to_ir(&root)
        .expect("live palace must read");
    let mut by_kind: HashMap<&str, usize> = HashMap::new();
    for n in &notes {
        *by_kind.entry(n.kind.as_str()).or_insert(0) += 1;
    }

    // Verified against the live palace: 39,777 drawer rows
    // (2,281 of them diary), 7,525 closets, 959 KG entities, 810 KG
    // triples. The palace is live and append-mostly, so the floor is
    // asserted (>=) rather than equality.
    let drawer_rows =
        by_kind.get("drawer").copied().unwrap_or(0) + by_kind.get("diary_entry").copied().unwrap_or(0);
    assert!(drawer_rows >= 39_777, "drawer rows: {drawer_rows}");
    assert!(by_kind.get("diary_entry").copied().unwrap_or(0) >= 2_281);
    assert!(by_kind.get("closet_summary").copied().unwrap_or(0) >= 7_525);
    assert!(by_kind.get("kg_entity").copied().unwrap_or(0) >= 959);
    assert!(by_kind.get("kg_triple").copied().unwrap_or(0) >= 810);
    assert!(by_kind.get("tunnel").copied().unwrap_or(0) >= 1);

    // Spot-check fidelity invariants over the whole palace: stable keys
    // are unique and every chroma row carries its placement.
    let unique: std::collections::HashSet<&str> =
        notes.iter().map(|n| n.stable_source_key.as_str()).collect();
    assert_eq!(unique.len(), notes.len());
    for n in notes
        .iter()
        .filter(|n| matches!(n.kind.as_str(), "drawer" | "diary_entry" | "closet_summary"))
    {
        assert!(n.frontmatter.contains_key("wing"), "{} missing wing", n.stable_source_key);
        assert!(n.frontmatter.contains_key("room"), "{} missing room", n.stable_source_key);
        assert!(n.frontmatter.contains_key("filed_at"), "{} missing filed_at", n.stable_source_key);
    }
}
