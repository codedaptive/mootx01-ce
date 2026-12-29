use super::JevJudgeGroup;

/// The cut Jev's p(true) is compared against for `group`: the p(true) that
/// maximises Youden's J (true positive rate + true negative rate - 1) over the
/// group's training facts, truth `true` positive and `false` / `trivial`
/// negative, the lowest such value on a tie; a fact is kept when
/// p(true) >= cut. Actions 0.89, states 0.76, fact (every other template, both
/// shapes) 0.75. Swift twin: `JevJudgeCuts`.
pub fn jev_cut(group: JevJudgeGroup) -> f64 {
    match group {
        JevJudgeGroup::Actions => 0.89,
        JevJudgeGroup::States => 0.76,
        JevJudgeGroup::Fact => 0.75,
    }
}
