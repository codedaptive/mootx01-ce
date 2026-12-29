// noun.rs: the eight storage shapes and their roles.

use super::NounRole;

/// Eight storage shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Noun {
    Drawer,
    Tunnel,
    KgFact,
    Vector,
    DiaryEntry,
    Proposal,
    Association,
    LearnedReference,
}

impl Noun {
    /// All eight nouns in declaration order.
    pub const ALL: [Noun; 8] = [
        Noun::Drawer,
        Noun::Tunnel,
        Noun::KgFact,
        Noun::Vector,
        Noun::DiaryEntry,
        Noun::Proposal,
        Noun::Association,
        Noun::LearnedReference,
    ];

    /// The one noun of the language.
    pub const PRIMARY: Noun = Noun::Drawer;

    /// How this shape relates to the drawer.
    pub fn role(self) -> NounRole {
        match self {
            Noun::Drawer => NounRole::Primary,
            Noun::KgFact | Noun::Vector => NounRole::Rung,
            Noun::Tunnel | Noun::DiaryEntry | Noun::Association => NounRole::Structure,
            Noun::Proposal | Noun::LearnedReference => NounRole::Product,
        }
    }
}
