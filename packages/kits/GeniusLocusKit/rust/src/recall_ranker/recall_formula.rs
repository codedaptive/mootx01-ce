// RecallFormula: the named formulas the Ranker can apply; its impl blocks are in recall_formula/.

mod columns_read;
mod naming;

/// The named formulas the Ranker can apply. `as_str` is the name a
/// `RecallShape::formula` or the manifest key `recall_formula` carries; the
/// names are a wire contract, read by the fit script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecallFormula {
    /// The unionBest weighted-column score: every normalised column times its
    /// adaptive budget times its Shape lane weight, plus the agreement and
    /// pinned bonuses. The span and cross columns (raw on the rows) are
    /// min-max normalised over the pool here and read through their own
    /// budget slices (`signal:span`, `signal:cross`; per-lane keys `span`,
    /// `cross`); a column no row was scored for is absent and its slice
    /// redistributes. The formula uses the cross column when scored and never
    /// asks for it (`reads_cross` is false).
    Weighted,
    /// The normalised lane-rank score (`rows.final_score`) as is.
    Raw,
    /// `Raw` scaled by the dense discrimination factor.
    Discriminative,
    /// Weighted reciprocal-rank fusion over the lane ranks:
    /// `Σ_lane w_lane / (k + rank)`, `k = 60`, over every lane in
    /// `ctx.rrf_lanes` that ranked the row, each at its Shape weight. The
    /// hybrid and corpus-only lanes hand it their list lanes (locus, bm25,
    /// hamming); union-best hands it every lane the rows carry a rank for
    /// (`LANE_RANK_KEYS`), so a Shape or manifest that names `rrf` fuses the
    /// span and cross orders beside the supply lanes.
    Rrf,
    /// The lexical column alone.
    Lexical,
    /// `ln(1 + vector + dense + span) − bm25Penalty × bm25` over the
    /// normalised columns. Parameters: `bm25Penalty` (0.55).
    LogBlend,
    /// Rank consensus: each lane awards `1 / (k + rank)` to the rows it
    /// ranked, plus a bonus per lane that placed the row in the top 5, 10 or
    /// 20. Parameters: `k` (60), `bonusTop5` (0.05), `bonusTop10` (0.02),
    /// `bonusTop20` (0.01).
    RankConsensus,
    /// The cross-encoder's verdict: rows the pair classifier scored rank by
    /// their best logit, above every row it did not score, which keep their
    /// `final_score` order below.
    CrossRerank,
    /// Log agreement over the rank utilities:
    /// `Σ_lane (w_lane / Σw) × ln u_lane` over the participating lanes that
    /// ranked the row, the weighted geometric mean's order. The rank utility
    /// is `u = (N − rank + 0.5) / N` over the pool of N rows. Parameters: the
    /// lane weights `w_locus` 0, `w_graph` 0, `w_bm25` 1, `w_hamming` 0,
    /// `w_dense` 1, `w_span` 1, `w_cross` 1 (weight 0 = not participating)
    /// and `missing` 0 (at 1 a participating lane that did not rank the row
    /// counts at the worst utility `0.5 / N` instead of dropping out). A row
    /// no participating lane ranked scores as one lane at the worst utility.
    LogAgreement,
    /// Soft OR over the rank utilities: `(Σ (w / Σw) × u^p)^(1/p)`; as `p`
    /// grows the strongest lane decides. Parameters as `LogAgreement` plus
    /// `p` 2.
    SoftOr,
    /// Soft AND over the rank utilities: `1 − (Σ (w / Σw) × (1 − u)^p)^(1/p)`;
    /// as `p` grows the weakest lane decides. Parameters as `SoftOr`.
    SoftAnd,
    /// Learned evidence: `Σ_lane w_lane × e_lane_bucket(rank)`, bits per lane
    /// and rank bucket learned offline and carried by the manifest's
    /// `recall_formula_params` as `e_<lane>_<bucket>` (buckets 0…6 are ranks
    /// 1, 2–3, 4–5, 6–10, 11–20, 21–50, 51+; 7 is unranked). A lane without an
    /// entry for the row's bucket contributes nothing. Parameters: the lane
    /// weights of `LogAgreement` and the table.
    Evidence,
}
