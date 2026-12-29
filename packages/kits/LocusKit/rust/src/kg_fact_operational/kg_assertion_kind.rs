/// How firmly the fact is asserted. Per spec § 5.6. Contiguous
/// encoding; 4 used, 4 reserved.
///
/// `Asserted` is the default (the extractor stands behind the
/// triple). `Inferred` marks derived facts that did not appear
/// verbatim in the source. `Hypothesized` is provisional and
/// downgrades retrieval weight. `Contradicted` records that another
/// fact disputes this one without retracting either — the resolution
/// happens at retrieval time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum KGAssertionKind {
    Asserted = 0,
    Inferred = 1,
    Hypothesized = 2,
    Contradicted = 3,
}
