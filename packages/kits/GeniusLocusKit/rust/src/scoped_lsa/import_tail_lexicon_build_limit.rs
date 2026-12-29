// scoped_lsa/import_tail_lexicon_build_limit.rs — the bound on wing lexicons an import tail
// builds inline.

use crate::EstateCoordinator;

impl EstateCoordinator {
    /// The wing lexicons an import tail builds inline before it leaves the
    /// rest to the duty drain. Each build reads its whole wing and rewrites
    /// the wing's payload in one transaction, and an import part that touches
    /// hundreds of wings (one wing per person) rebuilt every one of them, per
    /// part, over a wing that keeps growing: minutes of tail per part, all of
    /// it queued ahead of the next part's writes. The wings past this bound
    /// are reported owed (`deferredToDrain`); their counts are already folded
    /// and dirty from the import's own writes, so the wing-lexicon duty census
    /// counts each one and the duty builds it, one wing a batch.
    pub const IMPORT_TAIL_LEXICON_BUILD_LIMIT: usize = 16;
}
