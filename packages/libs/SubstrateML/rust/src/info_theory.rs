// info_theory.rs
//
// Information-theoretic primitives per cookbook § 8.11.
//
// All units in bits (log base 2). The reference does not check that inputs
// are non-negative or normalized; it preconditions equal lengths for paired
// inputs. Callers are responsible for the rest.

mod information_theory;
mod information_theory_impl;

pub use information_theory::InformationTheory;

#[cfg(test)]
mod tests {
    use super::*;

    const TOL: f32 = 1e-5;

    #[test]
    fn entropy_certain_is_zero() {
        assert!(InformationTheory::entropy(&[1.0]).abs() < TOL);
        assert!(InformationTheory::entropy(&[1.0, 0.0, 0.0]).abs() < TOL);
    }

    #[test]
    fn entropy_fair_coin() {
        assert!((InformationTheory::entropy(&[0.5, 0.5]) - 1.0).abs() < TOL);
    }

    #[test]
    fn entropy_uniform_four() {
        assert!((InformationTheory::entropy(&[0.25, 0.25, 0.25, 0.25]) - 2.0).abs() < TOL);
    }

    #[test]
    fn entropy_skips_zeros() {
        assert!((InformationTheory::entropy(&[0.5, 0.5, 0.0]) - 1.0).abs() < TOL);
    }

    #[test]
    fn kl_self_is_zero() {
        let p = [0.1, 0.2, 0.3, 0.4];
        assert!(InformationTheory::kl_divergence(&p, &p).abs() < TOL);
    }

    #[test]
    fn kl_non_negative() {
        let p = [0.7, 0.2, 0.1];
        let q = [0.3, 0.3, 0.4];
        assert!(InformationTheory::kl_divergence(&p, &q) >= -TOL);
    }

    #[test]
    fn kl_asymmetric() {
        let p = [0.7, 0.2, 0.1];
        let q = [0.3, 0.3, 0.4];
        assert_ne!(InformationTheory::kl_divergence(&p, &q), InformationTheory::kl_divergence(&q, &p));
    }

    #[test]
    fn cross_entropy_equals_entropy_on_self() {
        let p = [0.25, 0.25, 0.5];
        assert!((InformationTheory::cross_entropy(&p, &p) - InformationTheory::entropy(&p)).abs() < TOL);
    }

    #[test]
    fn js_self_is_zero() {
        let p = [0.2, 0.3, 0.5];
        assert!(InformationTheory::jensen_shannon(&p, &p).abs() < TOL);
    }

    #[test]
    fn js_symmetric_and_bounded() {
        let p = [1.0, 0.0];
        let q = [0.0, 1.0];
        let jspq = InformationTheory::jensen_shannon(&p, &q);
        let jsqp = InformationTheory::jensen_shannon(&q, &p);
        assert!((jspq - jsqp).abs() < TOL);
        assert!(jspq >= -TOL && jspq <= 1.0 + TOL);
        assert!((jspq - 1.0).abs() < TOL);
    }

    #[test]
    fn mi_independent_is_zero() {
        let joint = vec![vec![0.25, 0.25], vec![0.25, 0.25]];
        assert!(InformationTheory::mutual_information(&joint).abs() < TOL);
    }

    #[test]
    fn mi_perfect_correlation() {
        let joint = vec![vec![0.5, 0.0], vec![0.0, 0.5]];
        assert!((InformationTheory::mutual_information(&joint) - 1.0).abs() < TOL);
    }

    #[test]
    fn empty_joint_returns_sentinel() {
        assert_eq!(InformationTheory::normalized_mutual_information(&[]), 0.0);
    }

    #[test]
    fn ragged_joint_returns_sentinel() {
        let ragged = vec![vec![0.5, 0.5], vec![0.3]];
        assert_eq!(InformationTheory::normalized_mutual_information(&ragged), 0.0);
    }

    #[test]
    fn single_row_returns_zero() {
        let joint = vec![vec![0.3, 0.7]];
        assert_eq!(InformationTheory::normalized_mutual_information(&joint), 0.0);
    }

    #[test]
    fn perfect_correlation_nmi_is_one() {
        let correlated = vec![vec![0.5, 0.0], vec![0.0, 0.5]];
        assert!((InformationTheory::normalized_mutual_information(&correlated) - 1.0).abs() < TOL);
    }

    #[test]
    fn independence_nmi_is_zero() {
        let independent = vec![vec![0.25, 0.25], vec![0.25, 0.25]];
        assert!(InformationTheory::normalized_mutual_information(&independent).abs() < TOL);
    }
}
