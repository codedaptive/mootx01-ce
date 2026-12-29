// noun_role.rs: a storage shape's relationship to the drawer.

/// A storage shape's relationship to the drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NounRole {
    Primary,
    Rung,
    Structure,
    Product,
}
