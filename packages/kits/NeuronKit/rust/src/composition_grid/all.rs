// composition_grid/all.rs
//
// The `all` function.

use crate::reduction_composition::{ReductionComposition, WeightedSignal};
use crate::reduction_signals::ReductionSignal::{
    Assembly, Bm25, Dense, Hamming, Lattice, Matrix, Mmr, TemporalState, TemporalText, Text,
    TokenExact, Vector,
};

/// Every composition in the grid, in a stable enumeration order. Single-signal compositions isolate one
/// signal's contribution; combined and weighted-all compositions test
/// interactions.
pub fn all() -> Vec<ReductionComposition> {
    #[allow(unused_mut)]
    let mut grid = vec![
        // --- single-signal isolations ---
        ReductionComposition::new("text", vec![WeightedSignal::new(Text)]),
        ReductionComposition::new("hamming", vec![WeightedSignal::new(Hamming)]),
        ReductionComposition::new("matrix", vec![WeightedSignal::new(Matrix)]),
        ReductionComposition::new("lattice", vec![WeightedSignal::new(Lattice)]),
        ReductionComposition::new("tokenExact", vec![WeightedSignal::new(TokenExact)]),
        ReductionComposition::new("bm25", vec![WeightedSignal::new(Bm25)]),
        ReductionComposition::new("vector", vec![WeightedSignal::new(Vector)]),
        // --- pairwise / combination compositions ---
        ReductionComposition::new(
            "hamming+tokenExact",
            vec![WeightedSignal::new(Hamming), WeightedSignal::new(TokenExact)],
        ),
        ReductionComposition::new(
            "hamming+text",
            vec![WeightedSignal::new(Hamming), WeightedSignal::new(Text)],
        ),
        ReductionComposition::new(
            "text+matrix",
            vec![WeightedSignal::new(Text), WeightedSignal::new(Matrix)],
        ),
        ReductionComposition::new(
            "lattice+hamming",
            vec![WeightedSignal::new(Lattice), WeightedSignal::new(Hamming)],
        ),
        ReductionComposition::new(
            "text+tokenExact",
            vec![WeightedSignal::new(Text), WeightedSignal::new(TokenExact)],
        ),
        // --- diversity-aware composition ---
        ReductionComposition::with_lambda(
            "text+mmr",
            vec![WeightedSignal::new(Text), WeightedSignal::new(Mmr)],
            0.7,
        ),
        // --- T3 temporal: current-over-superseded ---
        ReductionComposition::new("temporalState", vec![WeightedSignal::new(TemporalState)]),
        ReductionComposition::new("temporalText", vec![WeightedSignal::new(TemporalText)]),
        ReductionComposition::new(
            "temporal",
            vec![
                WeightedSignal::new(TemporalState),
                WeightedSignal::new(TemporalText),
            ],
        ),
        ReductionComposition::new(
            "text+temporal",
            vec![
                WeightedSignal::weighted(Text, 1.0),
                WeightedSignal::weighted(TemporalText, 0.8),
                WeightedSignal::weighted(TemporalState, 0.4),
            ],
        ),
        // --- T4 split-fact assembly ---
        ReductionComposition::new(
            "text+assembly",
            vec![WeightedSignal::new(Text), WeightedSignal::new(Assembly)],
        ),
        ReductionComposition::new(
            "tokenExact+assembly",
            vec![WeightedSignal::new(TokenExact), WeightedSignal::new(Assembly)],
        ),
        // --- T5 association: matrix co-occurrence ---
        ReductionComposition::new(
            "matrix-weighted",
            vec![
                WeightedSignal::weighted(Text, 1.0),
                WeightedSignal::weighted(Matrix, 0.8),
            ],
        ),
        ReductionComposition::new(
            "matrix+hamming",
            vec![WeightedSignal::new(Matrix), WeightedSignal::new(Hamming)],
        ),
        // --- T2 / T5 semantic: the dense float lane ---
        // --- weighted-all: every PER-CANDIDATE signal, weighted ---
        ReductionComposition::new(
            "weighted-all",
            vec![
                WeightedSignal::weighted(Text, 1.0),
                WeightedSignal::weighted(TokenExact, 0.8),
                WeightedSignal::weighted(Hamming, 0.5),
                WeightedSignal::weighted(Dense, 0.5),
                WeightedSignal::weighted(Matrix, 0.3),
                WeightedSignal::weighted(Vector, 0.3),
                WeightedSignal::weighted(TemporalText, 0.3),
                WeightedSignal::weighted(TemporalState, 0.2),
                WeightedSignal::weighted(Lattice, 0.2),
                WeightedSignal::weighted(Bm25, 0.2),
            ],
        ),
        // --- composite: cookbook §8.4; weights are the §8.4 alphas.
        ReductionComposition::new(
            "composite",
            vec![
                WeightedSignal::weighted(
                    Lattice,
                    substrate_ml::composite_distance::CompositeDistance::DEFAULT_ALPHA_LATTICE,
                ),
                WeightedSignal::weighted(
                    Hamming,
                    substrate_ml::composite_distance::CompositeDistance::DEFAULT_ALPHA_FINGERPRINT,
                ),
            ],
        ),
    ];
    // The whole-record float lane composition: the `dense` signal carries the
    // cosine over the pooled float embedding; text breaks near-ties.
    // Declared before weighted-all so the benchmarker fixture order and the grid
    // order agree.
    {
        let slot = grid
            .iter()
            .position(|c| c.name == "weighted-all")
            .unwrap_or(grid.len());
        grid.insert(
            slot,
            ReductionComposition::new(
                "dense-fused",
                vec![
                    WeightedSignal::weighted(Dense, 1.0),
                    WeightedSignal::weighted(Text, 0.3),
                ],
            ),
        );
    }
    grid
}
