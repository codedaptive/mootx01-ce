/// The kind of row this proposal targets. Per cookbook §2.4 bits 6–11.
/// Contiguous encoding; 7 used (raws 0..6).
///
/// `NoneBrandNew` marks a proposal that creates a row not yet in the
/// substrate (e.g. a `NewTunnel` proposal), where `target_row_id` is
/// empty. `SystemState` (raw 6) targets the estate's own state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ProposalTargetObjectType {
    Drawer = 0,
    Tunnel = 1,
    Kgfact = 2,
    Association = 3,
    NoneBrandNew = 4,
    AmbientSample = 5,
    SystemState = 6,
}
