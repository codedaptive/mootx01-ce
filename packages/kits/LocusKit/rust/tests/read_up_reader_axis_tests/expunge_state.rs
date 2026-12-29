// codechi:test zit
//! Vector 3: undeclared target state raws expunge as Rejected; declared ones match the pinned table.

use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::*;

// --- expunge: the target's state, undeclared raws as Rejected ---------------

/// The declared state raws. Every other raw is undeclared and reads as Rejected.
const DECLARED_STATES: [i64; 10] = [0, 1, 2, 3, 16, 17, 18, 19, 32, 33];

/// One Normal drawer in state raw `raw`, expunged under the Secret ceiling so
/// the sensitivity never decides the outcome. Each call uses its own estate.
fn state_view(raw: i64) -> Result<ExpungeView, String> {
    let f = fixture("r128-state");
    let id = capture(&f, &format!("r128 state raw {raw}"), NOW + raw);
    set_access(&f, &id, raw, 0);
    let before = before_state(&f, &id);
    expunge_view(&f, &id, AdjectiveSensitivity::Secret, NOW + 10_000 + raw, &before)
}

/// The observed outcome for each declared state raw, written out as a table.
/// - 0, 1, 2 (living, Cluster A): tombstoned.
/// - 3 (Accepted): refused as `DisciplineViolation` by the ever-accepted check
///   (S-3), before the gate runs.
/// - 16 to 19 (Cluster B) and 32 (Rejected): tombstoned.
/// - 33 (Tombstoned): refused as `InvalidContent` by the audit gate, which does
///   not admit a re-tombstone of a row that is already tombstoned. The row is
///   left as it was.
fn declared_state_expectation(raw: i64) -> Result<ExpungeView, &'static str> {
    match raw {
        0 | 1 | 2 | 16 | 17 | 18 | 19 | 32 => Ok(tombstoned_view()),
        3 => Err("DisciplineViolation"),
        33 => Err("InvalidContent"),
        other => panic!("raw {other} is not a declared state raw"),
    }
}

/// Vector 3, the undeclared raws. The outcome for every undeclared raw (the
/// reserved gaps 4-15, 20-31 and 34-63) equals the outcome for raw 32, the
/// declared Rejected raw that undeclared raws read as.
#[test]
fn expunge_undeclared_state_raws_match_rejected() {
    let rejected = state_view(32);
    assert_eq!(rejected, Ok(tombstoned_view()), "raw 32 (Rejected) is the reference outcome");
    let mut mismatches = Vec::new();
    for raw in RAW_RANGE {
        if DECLARED_STATES.contains(&raw) {
            continue;
        }
        let observed = state_view(raw);
        if observed != rejected {
            mismatches.push(format!("undeclared state raw {raw}: observed {observed:?}, raw 32 gives {rejected:?}"));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

/// Vector 3, the declared raws. Each declared state raw's outcome is pinned to the
/// table in `declared_state_expectation`.
#[test]
fn expunge_declared_state_raws_match_the_pinned_table() {
    let mut mismatches = Vec::new();
    for raw in DECLARED_STATES {
        let observed = state_view(raw);
        let expected = declared_state_expectation(raw);
        let matches = match (&observed, &expected) {
            (Ok(view), Ok(want)) => view == want,
            (Err(kind), Err(want)) => kind == want,
            _ => false,
        };
        if !matches {
            mismatches.push(format!("declared state raw {raw}: observed {observed:?}, expected {expected:?}"));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
