//! Anticipation — the learned action→outcome model (SPEC § 7.4, Lens 4
//! Prediction). Given observed action→outcome events, learn which actions
//! reliably reach a desired target outcome, ranked by the Wilson lower bound so
//! a few lucky successes don't outrank a well-evidenced action. "To reach Y,
//! you tend to do X." Surfaces SubstrateML's ActionOutcomeMatrix + Wilson
//! bound; owns no math (I-17). Pure and total (I-18, B-8).

mod action_observation;
mod action_prediction;
mod anticipate;

pub use action_observation::ActionObservation;
pub use action_prediction::ActionPrediction;
pub use anticipate::anticipate;

#[cfg(test)]
mod tests {
    // Tests assert SPEC § 7.4's claims about anticipation: a well-evidenced
    // action outranks a lucky thin one (Wilson ranking), below-threshold and
    // other-outcome actions are excluded, the result is capped to k, count
    // reflects total observations, the lens is deterministic, and it is total
    // over edge inputs.
    use super::*;

    fn obs(action: u8, outcome: u8, success: bool, n: usize) -> Vec<ActionObservation> {
        (0..n)
            .map(|_| ActionObservation {
                action,
                outcome,
                success,
            })
            .collect()
    }

    #[test]
    fn well_evidenced_action_outranks_lucky_thin_one() {
        let target = 1u8;
        let mut events = Vec::new();
        events.extend(obs(1, target, true, 18));
        events.extend(obs(1, target, false, 2)); // 18/20
        events.extend(obs(2, target, true, 2)); // 2/2, thin
        let preds = anticipate(&events, target, 10, 1);
        assert_eq!(
            preds[0].action, 1,
            "well-evidenced action ranks first by Wilson LB"
        );
        for pair in preds.windows(2) {
            assert!(
                pair[0].success_rate >= pair[1].success_rate,
                "descending Wilson LB"
            );
        }
    }

    #[test]
    fn filters_below_min_observations() {
        let target = 1u8;
        let mut events = Vec::new();
        events.extend(obs(1, target, true, 10));
        events.extend(obs(2, target, true, 2));
        let preds = anticipate(&events, target, 10, 5);
        assert!(preds.iter().any(|p| p.action == 1));
        assert!(
            !preds.iter().any(|p| p.action == 2),
            "below-threshold filtered"
        );
    }

    #[test]
    fn ignores_other_outcomes() {
        let mut events = Vec::new();
        events.extend(obs(1, 1, true, 10));
        events.extend(obs(2, 2, true, 10));
        let preds = anticipate(&events, 1, 10, 1);
        assert!(preds.iter().any(|p| p.action == 1));
        assert!(
            !preds.iter().any(|p| p.action == 2),
            "other-outcome action not predicted"
        );
    }

    #[test]
    fn capped_to_k() {
        let target = 1u8;
        let mut events = Vec::new();
        for a in 1..=5u8 {
            events.extend(obs(a, target, true, 10));
        }
        assert_eq!(anticipate(&events, target, 3, 1).len(), 3);
    }

    #[test]
    fn count_reflects_total_observations() {
        let target = 1u8;
        let mut events = Vec::new();
        events.extend(obs(1, target, true, 7));
        events.extend(obs(1, target, false, 3)); // 10 total
        let preds = anticipate(&events, target, 10, 1);
        assert_eq!(preds.iter().find(|p| p.action == 1).unwrap().count, 10);
    }

    #[test]
    fn deterministic() {
        let target = 1u8;
        let mut events = Vec::new();
        events.extend(obs(1, target, true, 8));
        events.extend(obs(2, target, true, 5));
        events.extend(obs(1, target, false, 2));
        assert_eq!(
            anticipate(&events, target, 10, 1),
            anticipate(&events, target, 10, 1)
        );
    }

    #[test]
    fn total_over_edge_inputs() {
        assert!(anticipate(&[], 1, 10, 1).is_empty());
        let events = obs(1, 1, true, 5);
        assert!(anticipate(&events, 1, 0, 1).is_empty());
    }
}
