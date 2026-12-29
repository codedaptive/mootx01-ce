// distillation_scorer/distillation_scorer_impl.rs
//
// Inherent impl of `DistillationScorer`: entropy, structural threshold, SNR,
// structural scores, dominant component and confidence.

use super::{DistillationSNR, DistillationScorer, ExtractedFeature, FeatureGraph};

impl DistillationScorer {
    // MARK: - Binary Entropy

    /// Binary entropy H(p) = −p·log₂(p) − (1−p)·log₂(1−p).
    /// Returns 0 at the boundaries p=0 and p=1 (entropy of certainty;
    /// convention: 0·log₂(0) = 0). Uses log2 throughout — NOT log or ln.
    pub(crate) fn binary_entropy(p: f32) -> f32 {
        if p <= 0.0 || p >= 1.0 {
            return 0.0;
        }
        -(p * p.log2()) - ((1.0 - p) * (1.0 - p).log2())
    }

    // MARK: - Stage 2: Structural (recurrence) Threshold

    /// Structural threshold for INTRA-ITEM distillation: a feature is structural
    /// iff it RECURS — appears in at least 2 of the item's M units (sentences).
    /// τ_struct = 2 / M, i.e. `df ≥ 2/M` ⟺ count ≥ 2.
    ///
    /// Distillation is intra-item: a single document is reduced from its own
    /// sentences, where
    /// the central entities recur across a MINORITY of sentences but dominate the
    /// one-off scaffolding tail. Requiring a majority discards the real core
    /// (`falcon` clears it; `database`/`migration`/`tables` do not) and the SNR
    /// gate then holds every prose item. "Recurs at least twice" is the correct
    /// intra-item rule — for one item, repetition is significance. Scale is
    /// handled upstream by the multi-level tree (bounded section units), so
    /// `count ≥ 2` never degrades to noise. (M=1 → τ=2.0, nothing recurs — an
    /// un-chunked single unit is correctly not distillable.)
    pub fn structural_threshold(m: usize) -> f32 {
        2.0_f32 / m as f32
    }

    /// Split features into structural (recurring) and episodic (one-off) sets.
    /// The structural set forms V_thresh — the input to the PMI coherence stage.
    pub fn apply_structural_threshold(
        features: &[ExtractedFeature],
        m: usize,
    ) -> (Vec<ExtractedFeature>, Vec<ExtractedFeature>) {
        let tau = Self::structural_threshold(m);
        let mut passing = Vec::new();
        let mut failing = Vec::new();
        for f in features {
            if f.doc_frequency >= tau {
                passing.push(f.clone());
            } else {
                failing.push(f.clone());
            }
        }
        (passing, failing)
    }

    // MARK: - SNR Gate

    /// Compute cluster SNR per §1 to gate distillation readiness.
    ///
    /// structural_signal = Σ df(f) for features with df ≥ τ_struct (recurring).
    /// episodic_noise    = Σ df(f) for features below threshold (one-off tail).
    /// snr               = structural_signal / max(episodic_noise, 1e-6)
    /// ready_to_distill  = snr ≥ 2.0
    ///
    /// Raw df accumulation is intentional: σ(f) is reserved for confidence weighting
    /// (compute_structural_scores / compute_confidence), NOT the SNR gate. The 1e-6
    /// floor prevents division by zero when all features are structural.
    pub fn compute_snr(features: &[ExtractedFeature], m: usize) -> DistillationSNR {
        let tau = Self::structural_threshold(m);
        let mut structural_signal: f32 = 0.0;
        let mut episodic_noise: f32 = 0.0;

        for f in features {
            if f.doc_frequency >= tau {
                // df — raw document frequency as structural weight
                structural_signal += f.doc_frequency;
            } else {
                // df — sub-threshold feature frequency as noise contribution
                episodic_noise += f.doc_frequency;
            }
        }

        let snr = structural_signal / episodic_noise.max(1e-6);
        DistillationSNR {
            snr,
            structural_signal,
            episodic_noise,
            ready_to_distill: snr >= 2.0,
        }
    }

    // MARK: - Stage 3: Structural Scores and PMI Graph

    /// Compute structural scores σ(f) = df × (1 − H(df)) for each feature in place.
    /// σ rewards features appearing often AND consistently — near 1.0 for universal features,
    /// near 0.0 for borderline-threshold features. Used for confidence weighting, not filtering.
    pub fn compute_structural_scores(features: &mut [ExtractedFeature]) {
        for f in features.iter_mut() {
            let df = f.doc_frequency;
            f.structural_score = df * (1.0 - Self::binary_entropy(df));
        }
    }

    /// Return the features in the dominant (highest-weight) connected component (F* per §4.4).
    /// Isolated features — those with PMI ≤ 0 with all neighbors — form singleton components
    /// and are passed over when a larger coherent cluster exists.
    /// Returns an empty Vec when the graph has no components.
    pub fn select_dominant_component(graph: &FeatureGraph) -> Vec<ExtractedFeature> {
        match graph.components.first() {
            Some(dominant) => dominant.iter().map(|&i| graph.nodes[i].clone()).collect(),
            None => vec![],
        }
    }

    // MARK: - Stage 5: Confidence

    /// Compute factoid confidence per §6.2.
    ///
    /// conf(F*) = mean_df(F*) × coherence_ratio(F*)
    ///
    /// mean_df(F*) = mean document frequency of selected features.
    /// coherence_ratio = |F*| / |V_thresh| — penalizes fragmented V_thresh.
    ///
    /// A cluster where all threshold-passing features cluster together scores
    /// conf = mean_df, while fragmented V_thresh (many isolated nodes) drives
    /// coherence_ratio toward 0.
    pub fn compute_confidence(
        selected: &[ExtractedFeature],
        all_threshold: &[ExtractedFeature],
    ) -> f32 {
        if selected.is_empty() || all_threshold.is_empty() {
            return 0.0;
        }
        let mean_df: f32 = selected.iter().map(|f| f.doc_frequency).sum::<f32>()
            / selected.len() as f32;
        let coherence_ratio = selected.len() as f32 / all_threshold.len() as f32;
        mean_df * coherence_ratio
    }
}
