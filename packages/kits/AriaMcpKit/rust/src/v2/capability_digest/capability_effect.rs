/// The externally visible effect that contributes to a capability digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityEffect {
    Read,
    Write,
}
