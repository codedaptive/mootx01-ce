// surface_target.rs: the (Verb, Noun) pairs the GLK surface routes.

use super::{Acceptance, Noun, Verb};

/// A (Verb, Noun) pair the GLK surface routes against an existing
/// operand noun in the lexicon's §7.2 matrix sense.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceTarget {
    pub verb: Verb,
    pub noun: Noun,
}

impl SurfaceTarget {
    /// The seven surface targets the §7.2 matrix accepts. The two
    /// substrate-driven verbs (propose, associate) are excluded because
    /// the matrix has no row that accepts them: both verbs create products
    /// without targeting an existing instance of a noun.
    pub const ALL: [SurfaceTarget; 7] = [
        SurfaceTarget {
            verb: Verb::Capture,
            noun: Noun::Drawer,
        },
        SurfaceTarget {
            verb: Verb::Recall,
            noun: Noun::Drawer,
        },
        SurfaceTarget {
            verb: Verb::Mutate,
            noun: Noun::Drawer,
        },
        SurfaceTarget {
            verb: Verb::Withdraw,
            noun: Noun::Drawer,
        },
        SurfaceTarget {
            verb: Verb::Expunge,
            noun: Noun::Drawer,
        },
        SurfaceTarget {
            verb: Verb::Reanchor,
            noun: Noun::Drawer,
        },
        SurfaceTarget {
            verb: Verb::Learn,
            noun: Noun::LearnedReference,
        },
    ];

    /// True when every surface target is in the §7.2 matrix.
    pub fn every_target_accepted() -> bool {
        Self::ALL
            .iter()
            .all(|t| Acceptance::accepts(t.noun, t.verb))
    }
}
