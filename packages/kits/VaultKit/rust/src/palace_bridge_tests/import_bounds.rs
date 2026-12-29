// codechi:test rit
use genius_locus_kit::EncodeSpeed;

use super::support::{fixture_palace_root, open_estate, NOW};
use crate::mem_palace_chroma_adapter::MemPalaceImportLimits;
use crate::palace_bridge::PalaceBridge;
use crate::test_support::TempPath;

// MARK: - Import bounds on the live import path
//
// PalaceBridge is the path behind `moot_palace_import`, so the ceilings
// that protect the adapter must protect it too.

#[test]
fn bridge_row_cap_bounds_the_knowledge_graph_scan_too() {
    let (coordinator, handle) = open_estate();
    let mut bridge = PalaceBridge::with_limits(
        coordinator,
        MemPalaceImportLimits {
            max_import_rows: 39,
            ..MemPalaceImportLimits::default()
        },
    );
    let err = bridge
        .import_palace(
            &fixture_palace_root(),
            &handle,
            NOW,
            None,
            EncodeSpeed::Foreground,
        )
        .expect_err("the row cap must reject this palace");
    let message = err.to_string();
    assert!(message.contains("max_import_rows"), "{message}");
    assert!(message.contains("SQLite rows"), "{message}");
    // Row 40 is the second KG entity — proof the breach happened INSIDE
    // the knowledge-graph scan and not earlier in the chroma section.
    assert!(
        message.contains("40"),
        "the breach must occur on a knowledge-graph row, not in chroma: {message}"
    );
}

#[test]
fn bridge_rejects_oversized_tunnels_json_before_reading_it() {
    let (coordinator, handle) = open_estate();
    let root_guard = TempPath::dir("palacebridge-bounds");
    let root = root_guard.path();
    let src = fixture_palace_root();
    std::fs::create_dir_all(root.join("palace")).expect("create palace dir");
    std::fs::copy(
        src.join("palace/chroma.sqlite3"),
        root.join("palace/chroma.sqlite3"),
    )
    .expect("copy chroma");
    std::fs::copy(
        src.join("knowledge_graph.sqlite3"),
        root.join("knowledge_graph.sqlite3"),
    )
    .expect("copy kg");
    // Oversized AND malformed: a "malformed" diagnostic would prove the
    // file had been read and parsed before its size was checked.
    std::fs::write(root.join("tunnels.json"), "x".repeat(4096)).expect("write tunnels");

    let mut bridge = PalaceBridge::with_limits(
        coordinator,
        MemPalaceImportLimits {
            max_tunnels_json_bytes: 1024,
            ..MemPalaceImportLimits::default()
        },
    );
    let err = bridge
        .import_palace(
            root,
            &handle,
            NOW,
            None,
            EncodeSpeed::Foreground,
        )
        .expect_err("the tunnels.json cap must reject this palace");
    let message = err.to_string();

    assert!(message.contains("max_tunnels_json_bytes"), "{message}");
    assert!(message.contains("4096"), "must name the OBSERVED value: {message}");
    assert!(message.contains("1024"), "must name the LIMIT: {message}");
    assert!(!message.contains("malformed"), "{message}");
}
