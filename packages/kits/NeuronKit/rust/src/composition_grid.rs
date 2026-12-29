//! THE ABLATION GRID — the named set of reduction compositions the gauntlet
//! ranks.
//!
//! This is an ABLATION, not a tournament: every composition is kept (a
//! non-winner serves other recall needs). None is pre-judged; the gauntlet
//! ranks them. The grid is data — each entry is a `ReductionComposition` value.
//!
//! The name set, term sets, weights, and `mmr_lambda` values must stay identical
//! across both ports. The grid-sync conformance test
//! (`tests/composition_grid_sync.rs`) asserts every name in the package-local
//! fixture `packages/kits/NeuronKit/conformance/composition-grid.json` exists
//! here, in the fixture's order — so a divergence between either port's grid and
//! the benchmarker's column list fails tests in both languages.

mod default_name;
mod all;
mod names;
mod named;
mod named_with_tuning;
mod is_known;
mod by_name;

pub use default_name::DEFAULT_NAME;
pub use all::all;
pub use names::names;
pub use named::named;
pub use named_with_tuning::named_with_tuning;
pub use is_known::is_known;

#[cfg(test)]
use crate::reduction_signals::ReductionSignal::{Dense, Text};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_text_and_first() {
        assert_eq!(DEFAULT_NAME, "text");
        assert_eq!(all()[0].name, "text");
    }

    #[test]
    fn named_unknown_falls_back_to_text() {
        assert_eq!(named(Some("no-such-composition")).name, "text");
        assert_eq!(named(None).name, "text");
    }

    #[test]
    fn no_duplicate_names() {
        let mut names = names();
        names.sort();
        let before = names.len();
        names.dedup();
        assert_eq!(before, names.len(), "duplicate composition names in grid");
    }

    #[test]
    fn dense_fused_terms_match_swift() {
        let c = named(Some("dense-fused"));
        assert_eq!(c.terms.len(), 2);
        assert_eq!(c.terms[0].signal, Dense);
        assert_eq!(c.terms[0].weight, 1.0);
        assert_eq!(c.terms[1].signal, Text);
        assert_eq!(c.terms[1].weight, 0.3);
    }

    #[test]
    fn text_mmr_lambda_is_default() {
        assert_eq!(named(Some("text+mmr")).mmr_lambda, 0.7);
    }

    #[test]
    fn text_temporal_weights_match_swift() {
        let c = named(Some("text+temporal"));
        assert_eq!(c.terms.len(), 3);
        assert_eq!(c.terms[0].weight, 1.0); // text
        assert_eq!(c.terms[1].weight, 0.8); // temporalText
        assert_eq!(c.terms[2].weight, 0.4); // temporalState
    }

    #[test]
    fn is_known_recognizes_grid_names() {
        assert!(is_known("dense-fused"));
        assert!(is_known("text"));
        assert!(!is_known("bogus"));
    }
}
