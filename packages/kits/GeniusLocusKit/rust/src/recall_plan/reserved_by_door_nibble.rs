// ReservedByDoorNibble: a by-door word whose nibble for the door holds a reserved value.

/// A by-door word whose nibble for the door holds a reserved value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservedByDoorNibble {
    pub key: &'static str,
    pub door: usize,
    pub value: u8,
}
