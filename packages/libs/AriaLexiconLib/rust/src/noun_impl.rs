use crate::{Noun, NounRole};

impl Noun {
    /// Every shape, in declaration order.
    pub const ALL: [Noun; 8] = [
        Noun::Drawer, Noun::Tunnel, Noun::KgFact, Noun::Vector,
        Noun::DiaryEntry, Noun::Proposal, Noun::Association, Noun::LearnedReference,
    ];

    /// The one noun of the language.
    pub const PRIMARY: Noun = Noun::Drawer;

    /// The camelCase wire string for this noun. Variants are PascalCase;
    /// serde produces the same string.
    pub fn as_str(self) -> &'static str {
        match self {
            Noun::Drawer          => "drawer",
            Noun::Tunnel          => "tunnel",
            Noun::KgFact          => "kgFact",
            Noun::Vector          => "vector",
            Noun::DiaryEntry      => "diaryEntry",
            Noun::Proposal        => "proposal",
            Noun::Association     => "association",
            Noun::LearnedReference => "learnedReference",
        }
    }

    /// Maps this shape to its role; the partition is 1 primary, 2 rung, 3 structure, 2 product.
    pub fn role(self) -> NounRole {
        match self {
            Noun::Drawer => NounRole::Primary,
            Noun::KgFact | Noun::Vector => NounRole::Rung,
            Noun::Tunnel | Noun::DiaryEntry | Noun::Association => NounRole::Structure,
            Noun::Proposal | Noun::LearnedReference => NounRole::Product,
        }
    }
}

#[cfg(test)]
#[path = "noun_impl_tests.rs"]
mod tests;
