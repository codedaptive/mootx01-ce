// codechi:test zut
//! The speaker-label and score-tie rules match the vector file.

use super::assert_rule_matches::assert_rule_matches;
use super::support::{SCORE_TIE_RULE, SPEAKER_LABEL_RULE};

#[test]
fn compression_label_matches_vector() {
    assert_rule_matches(SPEAKER_LABEL_RULE);
}

#[test]
fn compression_tie_matches_vector() {
    assert_rule_matches(SCORE_TIE_RULE);
}
