mod mutation_kind_impl;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MutationKind {
    Confirm,
    Reject,
    Contest,
    Supersede,
    AutomatedConfirm,
    Decay,
    Expire,
    LineageAdvance,
    ActuatorConfirm,
}
