/// One judge's verdict on one candidate. Swift twin: `FactJudgment`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FactJudgment {
    /// The on-device judge's confidence in [0, 1]; the estate's floor decides.
    Local { confidence: f64 },
    /// Jev's probability in [0, 1] and the cut of the candidate's template
    /// group: kept when `p_true >= cut` (the floor does not apply to it), with
    /// `p_true` as its confidence; dropped below.
    Jev { p_true: f64, cut: f64 },
    /// No judge decided: the parser's confidence stands.
    Unjudged,
}
