// codechi:test rit
//! Golden pins of `render_block` against the shared coaching fixtures (D, D2).

use std::fs;
use std::path::Path;

use aria_mcp::{mode_session_state::CoachingSnapshot, periodic_coach::render_block};

// MARK: - D. Golden-pin (shared fixture)

#[test]
fn golden_pin_coaching_fixture() {
    // Resolve the fixture path from the crate manifest directory (AriaMcpKit/rust).
    // The fixture is at:
    //   /path/to/AriaMcpKit/Tests/Conformance/modes_coaching_fixture.json
    // so its parent is the AriaMcpKit/ directory.
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    // CARGO_MANIFEST_DIR = .../AriaMcpKit/rust
    let fixture_path = Path::new(&manifest_dir)
        .parent()   // AriaMcpKit/
        .unwrap()
        .join("Tests/Conformance/modes_coaching_fixture.json");

    let data = fs::read_to_string(&fixture_path)
        .unwrap_or_else(|e| panic!("Failed to read fixture at {}: {}", fixture_path.display(), e));

    let parsed: serde_json::Value = serde_json::from_str(&data)
        .expect("Fixture JSON must be valid");

    let snap_json = parsed.get("snapshot").expect("Fixture must have 'snapshot'");
    let expected_block = parsed.get("expected_block")
        .and_then(|v| v.as_str())
        .expect("Fixture must have 'expected_block'");

    // Build the CoachingSnapshot from the fixture's JSON.
    let total_calls = snap_json["totalCalls"].as_u64().unwrap() as usize;

    let tool_counts: std::collections::HashMap<String, usize> = snap_json["toolCounts"]
        .as_object()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize)).collect())
        .unwrap_or_default();

    let bigram_counts: std::collections::HashMap<String, usize> = snap_json["bigramCounts"]
        .as_object()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize)).collect())
        .unwrap_or_default();

    let mode_attribution_counts: std::collections::HashMap<String, usize> =
        snap_json["modeAttributionCounts"]
            .as_object()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize)).collect())
            .unwrap_or_default();

    let snapshot = CoachingSnapshot {
        total_calls,
        tool_counts,
        bigram_counts,
        mode_attribution_counts,
    };

    let actual = render_block(&snapshot);

    assert_eq!(
        actual, expected_block,
        "Golden-pin mismatch.\nExpected:\n{}\n\nActual:\n{}",
        expected_block, actual
    );
}

// MARK: - D2. Golden-pin tiebreak (shared fixture)

/// Gate: when two modes have equal attribution count, the sort is ascending by
/// mode name (Filing < Recall). Without the tiebreak, HashMap iteration order
/// is non-deterministic and the modes line order would vary between runs.
#[test]
fn golden_pin_tie_fixture() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    let fixture_path = Path::new(&manifest_dir)
        .parent()
        .unwrap()
        .join("Tests/Conformance/modes_coaching_tie_fixture.json");

    let data = fs::read_to_string(&fixture_path)
        .unwrap_or_else(|e| panic!("Failed to read tie fixture at {}: {}", fixture_path.display(), e));

    let parsed: serde_json::Value = serde_json::from_str(&data)
        .expect("Tie fixture JSON must be valid");

    let snap_json = parsed.get("snapshot").expect("Tie fixture must have 'snapshot'");
    let expected_block = parsed.get("expected_block")
        .and_then(|v| v.as_str())
        .expect("Tie fixture must have 'expected_block'");

    let total_calls = snap_json["totalCalls"].as_u64().unwrap() as usize;

    let tool_counts: std::collections::HashMap<String, usize> = snap_json["toolCounts"]
        .as_object()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize)).collect())
        .unwrap_or_default();

    let bigram_counts: std::collections::HashMap<String, usize> = snap_json["bigramCounts"]
        .as_object()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize)).collect())
        .unwrap_or_default();

    let mode_attribution_counts: std::collections::HashMap<String, usize> =
        snap_json["modeAttributionCounts"]
            .as_object()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize)).collect())
            .unwrap_or_default();

    let snapshot = CoachingSnapshot {
        total_calls,
        tool_counts,
        bigram_counts,
        mode_attribution_counts,
    };

    let actual = render_block(&snapshot);

    assert_eq!(
        actual, expected_block,
        "Tiebreak golden-pin mismatch.\nExpected:\n{}\n\nActual:\n{}",
        expected_block, actual
    );
}

/// Golden-pin: template-5 with a genuine two-mode tie (Filing=3, Recall=3).
///
/// Verifies the name-ascending tiebreak in `top_mode` selects Filing over Recall
/// (F < R), producing "Focused Filing session" in the block. Without the tiebreak
/// `HashMap::iter().max_by_key()` is non-deterministic and could emit either
/// mode, causing intermittent cross-port parity failures.
///
/// Both Swift and Rust ports assert against the same
/// `modes_coaching_template5_tie_fixture.json` fixture.
#[test]
fn golden_pin_template5_tie_fixture() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    let fixture_path = Path::new(&manifest_dir)
        .parent()
        .unwrap()
        .join("Tests/Conformance/modes_coaching_template5_tie_fixture.json");

    let data = fs::read_to_string(&fixture_path)
        .unwrap_or_else(|e| panic!("Failed to read template-5 tie fixture at {}: {}", fixture_path.display(), e));

    let parsed: serde_json::Value = serde_json::from_str(&data)
        .expect("Template-5 tie fixture JSON must be valid");

    let snap_json = parsed.get("snapshot").expect("Fixture must have 'snapshot'");
    let expected_block = parsed.get("expected_block")
        .and_then(|v| v.as_str())
        .expect("Fixture must have 'expected_block'");

    let total_calls = snap_json["totalCalls"].as_u64().unwrap() as usize;

    let tool_counts: std::collections::HashMap<String, usize> = snap_json["toolCounts"]
        .as_object()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize)).collect())
        .unwrap_or_default();

    let bigram_counts: std::collections::HashMap<String, usize> = snap_json["bigramCounts"]
        .as_object()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize)).collect())
        .unwrap_or_default();

    let mode_attribution_counts: std::collections::HashMap<String, usize> =
        snap_json["modeAttributionCounts"]
            .as_object()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize)).collect())
            .unwrap_or_default();

    let snapshot = CoachingSnapshot {
        total_calls,
        tool_counts,
        bigram_counts,
        mode_attribution_counts,
    };

    let actual = render_block(&snapshot);

    assert_eq!(
        actual, expected_block,
        "Template-5 tie golden-pin mismatch — Filing must win over Recall (name-ascending tiebreak).\nExpected:\n{}\n\nActual:\n{}",
        expected_block, actual
    );
}
