//! `names_wing_scope`: Whether the chain names an explicit scope the lexical lane should read
//! scope-first: a wing (`InWing`) or an identity set (`IdIn`, spec B-11b).

/// Whether the chain names an explicit scope the lexical lane should read
/// scope-first: a wing (`InWing`) or an identity set (`IdIn`, spec B-11b).
/// Under either, the locus lane's admitted rows ARE the scope and the BM25
/// read ranks them (`bm25_top_k_by_source_within`) instead of the estate-wide
/// top list (`frontier_k` deep on the Hybrid and CorpusOnly lanes,
/// the plan's BM25 depth, `LEXICAL_DEPTH` outside tests, in the union-best fetch).
pub(crate) fn names_wing_scope(chain: &[locus_kit::filter::Filter]) -> bool {
    use locus_kit::filter::Filter;
    chain.iter().any(|f| match f {
        Filter::InWing(_) | Filter::IdIn(_) => true,
        Filter::All(inner) | Filter::Any(inner) => names_wing_scope(inner),
        _ => false,
    })
}
