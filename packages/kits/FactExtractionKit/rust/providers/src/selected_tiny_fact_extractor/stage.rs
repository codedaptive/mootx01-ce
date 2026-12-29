/// A prefetch pass's stage (`ShapedFactExtractor::prefetch`); `Find(pass)`
/// runs selector pass `pass` (one finder member) only.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage { Find(usize), Generate, Judge }
