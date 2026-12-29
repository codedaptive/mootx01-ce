/// Directionality of a tunnel — whether traversal is meaningful one
/// way, both ways, fully symmetric, or hub-like. Per spec § 5.6.
/// Contiguous encoding; 4 used, 4 reserved within the 3-bit field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum TunnelDirection {
    Directional = 0,
    Bidirectional = 1,
    Symmetric = 2,
    Hub = 3,
}
