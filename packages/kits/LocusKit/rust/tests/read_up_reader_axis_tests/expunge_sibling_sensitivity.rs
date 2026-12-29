// codechi:test rit
//! Vector 2: a lineage sibling's sensitivity is read up against the ceiling.

use std::collections::BTreeMap;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::adjectives::State;
use persistence_kit::*;

use super::support::*;

// --- expunge: a lineage sibling's sensitivity, read up -----------------------

/// Overwrites one text column of one stored drawer row (the lineage column the
/// expunge walk matches a sibling on).
fn write_text(storage: &dyn Storage, id: &str, column: &str, value: &str) {
    storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([(column.to_string(), TypedValue::Text(value.to_string()))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string())),
        )
        .expect("update drawer text column");
}

/// Vector 2. A Normal target and one lineage sibling at sensitivity raw `s`
/// share a lineage. The sibling is expunged iff its tier read up is within the
/// ceiling; otherwise it is left byte-identical and counted in
/// `skipped_above_unlock`, never named as refused.
#[test]
fn expunge_sibling_sensitivity_is_read_up_against_the_ceiling() {
    let f = fixture("r128-sibling");
    let mut mismatches = Vec::new();
    for raw in RAW_RANGE {
        for (label, ceiling_raw) in [("restricted", 32_i64), ("secret", 48_i64)] {
            let ceiling = AdjectiveSensitivity::from_raw(ceiling_raw);
            let target = capture(&f, &format!("r128 sibling target {label} raw {raw}"), NOW + raw);
            let sibling = capture(&f, &format!("r128 sibling {label} raw {raw}"), NOW + raw + 100);
            let lineage = f.estate.get_drawer(&target).expect("get").expect("target").lineage_id.to_string();
            write_text(f.storage.as_ref(), &sibling, "lineageID", &lineage);
            set_access(&f, &target, 0, 0);
            set_access(&f, &sibling, 0, raw);
            let sibling_before = before_state(&f, &sibling);

            let outcome = f
                .estate
                .expunge(&target, "r128 sibling", true, NOW + 10_000 + raw, true, ceiling, false);
            let outcome = match outcome {
                Ok(o) => o,
                Err(e) => {
                    mismatches.push(format!("{label}, sibling raw {raw}: expunge refused: {e}"));
                    continue;
                }
            };
            let sibling_state = stored_bitmap(f.storage.as_ref(), "drawers", &sibling, "adjectiveBitmap") & 63;
            let target_state = stored_bitmap(f.storage.as_ref(), "drawers", &target, "adjectiveBitmap") & 63;
            if target_state != State::Tombstoned.raw_value() {
                mismatches.push(format!("{label}, sibling raw {raw}: target is not tombstoned"));
            }
            // The ceiling is the caller's unlock: a sibling is within it iff its
            // tier read up does not exceed the ceiling's raw value.
            let expect_expunged = tier_up(raw) <= ceiling_raw;
            let sibling_content_now = f.estate.get_drawer(&sibling).expect("get").expect("sibling").content;
            let sibling_tombstoned = sibling_state == State::Tombstoned.raw_value();
            if sibling_tombstoned != expect_expunged {
                mismatches.push(format!(
                    "{label}, sibling raw {raw}: sibling tombstoned = {sibling_tombstoned}, expected {expect_expunged}"
                ));
            }
            if expect_expunged {
                if outcome.skipped_above_unlock != 0 {
                    mismatches.push(format!(
                        "{label}, sibling raw {raw}: skipped_above_unlock {}, expected 0",
                        outcome.skipped_above_unlock
                    ));
                }
            } else {
                if (sibling_state, sibling_content_now) != sibling_before {
                    mismatches.push(format!("{label}, sibling raw {raw}: skipped sibling was not left byte-identical"));
                }
                if outcome.skipped_above_unlock != 1 {
                    mismatches.push(format!(
                        "{label}, sibling raw {raw}: skipped_above_unlock {}, expected 1",
                        outcome.skipped_above_unlock
                    ));
                }
            }
            if !outcome.refused_sibling_ids.is_empty() {
                mismatches.push(format!(
                    "{label}, sibling raw {raw}: refused_sibling_ids {:?}, expected none",
                    outcome.refused_sibling_ids
                ));
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
