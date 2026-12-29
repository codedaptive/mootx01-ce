use crate::judge_candidate::judge_candidate;
use crate::row_kept::row_kept;
use crate::test_row::TestRow;
use fact_extraction_kit::{FactJudgment, FactSourceAccess};
use fact_extraction_kit_providers::FactJudgePackage;

/// `(true_passed, false_passed)`: the rows of kind `true`, and of any other
/// kind, the package's judge scores and the floor at `cut` keeps. A judge
/// error or a judgment that is not local fails, naming the row.
pub fn measured_counts(package_name: &str, package: &FactJudgePackage, rows: &[TestRow], cut: f64) -> (usize, usize) {
    let (mut true_passed, mut false_passed) = (0, 0);
    for row in rows {
        let score = match package.judge.judge(&judge_candidate(&row.claim), &row.text, &FactSourceAccess::LOCAL_ONLY) {
            Ok(FactJudgment::Local { confidence }) => confidence,
            other => panic!("{package_name}: row {}: {other:?}", row.row_id),
        };
        if !row_kept(cut, score) { continue }
        if row.kind == "true" { true_passed += 1 } else { false_passed += 1 }
    }
    (true_passed, false_passed)
}
