//! `QualificationProof`: the qualification proof check's conclusion.



/// What the qualification proof check concludes about a fact result's
/// exclusion reason (`validate_qualification_exclusions`).
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub(crate) enum QualificationProof {
    /// Every cited receipt is accepted here and matches the reason.
    Valid,
    /// The reason is well formed and nothing present contradicts it, but at
    /// least one cited receipt is not accepted here yet.
    Waiting,
    /// The reason, or a receipt it cites, fails a check.
    Refused,
}
