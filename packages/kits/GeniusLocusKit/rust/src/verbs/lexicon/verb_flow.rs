// verb_flow.rs: who initiates a verb.

/// Who initiates a verb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbFlow {
    CallerDriven,
    SubstrateDriven,
    GroundingDriven,
}
