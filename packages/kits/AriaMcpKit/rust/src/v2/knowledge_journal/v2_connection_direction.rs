//! `V2ConnectionDirection`: which edges a connection search follows.

#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum V2ConnectionDirection { Outgoing, Incoming, Both }
