// codechi:test rit
//! The upgrade command's grant re-issue lines and parsing of the command
//! named by the shared legacy-grant fix-it vectors.

use std::path::PathBuf;

use genius_locus_kit::legacy_wire_form_fix_it;
use serde_json::Value;

use super::grant_reissue_lines;
use crate::cli::{parse, Command};

/// Path from this crate (`apps/mootx01/rust`) to the shared vectors. Three levels
/// up is the repository root; the vectors live with the GeniusLocusKit kit so both
/// ports read one file.
const VECTORS_FROM_CRATE: &str =
    "../../../packages/kits/GeniusLocusKit/Tests/Conformance/grant_wire_form_vectors.json";

fn vectors() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(VECTORS_FROM_CRATE);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("shared vectors readable at {}: {e}", path.display()));
    serde_json::from_str(&text).expect("shared vectors are JSON")
}

/// A string field of a vector entry.
fn field<'a>(entry: &'a Value, key: &str) -> &'a str {
    entry[key].as_str().unwrap_or_else(|| panic!("vector field `{key}` is a string: {entry}"))
}

/// Twin of the Swift `UpgradeGrantWireFormStepTests.reissueLinesForReportedIDs`.
/// No ids give no lines, not a lone instruction; two ids give one warning line
/// each, in the order given, then the single instruction line.
#[test]
fn reissue_lines_for_reported_ids() {
    assert!(grant_reissue_lines(&[]).is_empty(), "no ids means no lines, not a lone instruction");
    assert_eq!(
        grant_reissue_lines(&["first".to_string(), "second".to_string()]),
        vec![
            "  ⚠ grant first was not converted to the 1.17 grant format and is refused until re-issued".to_string(),
            "  ⚠ grant second was not converted to the 1.17 grant format and is refused until re-issued".to_string(),
            "  ⚠ re-issue each grant listed above: issue a new grant with the same scope and lifetime to the same holder"
                .to_string(),
        ],
        "one line per id in order, then the single instruction line"
    );
}

/// The fix-it text is the one the vector pins and names `mootx01 upgrade`, and the
/// CLI maps that argument to the upgrade command. A refused grant tells the
/// operator to run `mootx01 upgrade`, so the argument must parse, or the advice
/// leads nowhere.
#[test]
fn grant_wire_form_fix_it_matches_the_vector_and_the_upgrade_argument_parses() {
    let vectors = vectors();
    for column in ["scope_json", "lifetime_json"] {
        let fix_it = legacy_wire_form_fix_it(column);
        assert_eq!(fix_it, field(&vectors["fix_it"], column), "fix-it text for {column}");
        assert!(
            fix_it.contains("`mootx01 upgrade`"),
            "the fix-it for {column} names the upgrade command: {fix_it}"
        );
    }
    let parsed = parse(&["upgrade".to_string()]);
    assert!(
        matches!(&parsed, Ok(Command::Upgrade { .. })),
        "the argument `upgrade` parses to Command::Upgrade, got {parsed:?}"
    );
}
