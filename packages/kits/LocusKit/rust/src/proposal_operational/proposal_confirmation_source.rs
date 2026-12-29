/// Who or what confirms this proposal. Per cookbook §2.4 bits 12–17.
/// Contiguous encoding; 4 used (raws 0..3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ProposalConfirmationSource {
    Human = 0,
    Agent = 1,
    AutomatedThreshold = 2,
    Actuator = 3,
}
