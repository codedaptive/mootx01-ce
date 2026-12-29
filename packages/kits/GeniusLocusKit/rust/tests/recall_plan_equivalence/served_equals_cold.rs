// codechi:test rit
// 1 and 2: a call served from the fetch cache equals the cold call, logs included.

use genius_locus_kit::recall::GLKRecallScoring;
use genius_locus_kit::recall_ranker::RecallFormula;
use locus_kit::filter::HydrationLevel;

use super::{cross_stage, four_drawer, mmr};
use super::support::{compare, request, NOW};

#[test]
// slow: the full fixture/scoring/hydration/formula/log matrix proves served and cold paths equivalent for every combination.
fn a_served_call_equals_the_cold_call() {
    // Each comparison runs 100 s after the last: past the 30 s window.
    let mut now = NOW + 1000;
    for fixture in [four_drawer(), mmr(), cross_stage()] {
        for scoring in [GLKRecallScoring::MatrixAware, GLKRecallScoring::Raw] {
            for hydration in [HydrationLevel::Full, HydrationLevel::Structured] {
                for formula in RecallFormula::ALL {
                    for log in [false, true] {
                        let label = format!("{} {scoring:?} {hydration:?} {} log={log}", fixture.name, formula.as_str());
                        compare(&fixture, request(&fixture, scoring, hydration, formula, "memory_search"), log, &label, now);
                        now += 100_000;
                    }
                }
            }
        }
    }
}
