// codechi:test zit
// 6-8: propose, associate and mutate-candidate emissions route through their verbs.

use std::sync::Arc;
use std::time::Duration;

use genius_locus_kit::{
    SchedulerAssociationFrame as AssociationFrame, SchedulerConcurrencyPolicy as ConcurrencyPolicy,
    SchedulerMutationKind as MutationKind, SchedulerProposalFrame as ProposalFrame,
    SchedulerProposalKind as ProposalKind, SchedulerResourceCostEstimate as ResourceCostEstimate,
    SchedulerSignalEmission as SignalEmission, SchedulerSignalRouteOutcome as SignalRouteOutcome,
    SchedulerSignalSpec as SignalSpec, SchedulerSignalTrigger as SignalTrigger,
};

use super::t0;
use super::support::make_scheduler;

#[test]
fn propose_emission_routes_through_propose_verb() {
    let mut s = make_scheduler();
    let spec = SignalSpec {
        name: "propose-emitter".into(),
        trigger: SignalTrigger::Interval {
            seconds: Duration::from_secs(1),
        },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|_| {
            vec![SignalEmission::Propose(ProposalFrame {
                target: "row-A".into(),
                kind: ProposalKind::TestPropose,
                justification: None,
            })]
        }),
    };
    let id = s.register(spec, t0());
    s.tick(t0() + 5_000_000_000).expect("tick");
    let report = s.report().into_iter().find(|r| r.signal_id == id).unwrap();
    assert_eq!(report.recent_outcomes.len(), 1);
    // NoopDispatcher mimics the verb surface's substrate-stub behaviour →
    // RoutedButVerbStubbed { verb: "propose" }.
    match &report.recent_outcomes[0] {
        SignalRouteOutcome::Routed { verb } | SignalRouteOutcome::RoutedButVerbStubbed { verb } => {
            assert_eq!(verb, "propose");
        }
        other => panic!("expected routed/routed_but_stubbed, got {:?}", other),
    }
}

#[test]
fn associate_emission_routes_through_associate_verb() {
    let mut s = make_scheduler();
    let spec = SignalSpec {
        name: "associate-emitter".into(),
        trigger: SignalTrigger::Interval {
            seconds: Duration::from_secs(1),
        },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|_| {
            vec![SignalEmission::Associate(AssociationFrame {
                a: "row-A".into(),
                b: "row-B".into(),
                weight: 0.5,
            })]
        }),
    };
    let id = s.register(spec, t0());
    s.tick(t0() + 5_000_000_000).expect("tick");
    let report = s.report().into_iter().find(|r| r.signal_id == id).unwrap();
    assert_eq!(report.recent_outcomes.len(), 1);
    match &report.recent_outcomes[0] {
        SignalRouteOutcome::Routed { verb } | SignalRouteOutcome::RoutedButVerbStubbed { verb } => {
            assert_eq!(verb, "associate");
        }
        other => panic!("expected routed/routed_but_stubbed, got {:?}", other),
    }
}

#[test]
fn mutate_candidate_routes_through_propose() {
    let mut s = make_scheduler();
    let spec = SignalSpec {
        name: "mutate-candidate-emitter".into(),
        trigger: SignalTrigger::Interval {
            seconds: Duration::from_secs(1),
        },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|_| {
            vec![SignalEmission::MutateCandidate {
                row_id: "row-A".into(),
                kind: MutationKind::Confirm,
            }]
        }),
    };
    let id = s.register(spec, t0());
    s.tick(t0() + 5_000_000_000).expect("tick");
    let report = s.report().into_iter().find(|r| r.signal_id == id).unwrap();
    // §11.1: mutate_candidate is routed through `propose`, so the
    // outcome verb is propose, not mutate.
    match &report.recent_outcomes[0] {
        SignalRouteOutcome::Routed { verb } | SignalRouteOutcome::RoutedButVerbStubbed { verb } => {
            assert_eq!(verb, "propose");
        }
        other => panic!("expected propose routing, got {:?}", other),
    }
}
