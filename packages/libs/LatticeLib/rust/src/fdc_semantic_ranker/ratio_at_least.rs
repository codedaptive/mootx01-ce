// fdc_semantic_ranker/ratio_at_least.rs — ratio_at_least, the integer dominance test.

pub(super) fn ratio_at_least(winner: i64, runner: i64, numerator: i64, denominator: i64) -> bool {
    winner > 0 && (runner == 0 || winner * denominator >= runner * numerator)
}
