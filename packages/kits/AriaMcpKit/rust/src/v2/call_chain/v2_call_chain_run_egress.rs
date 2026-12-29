use serde_json::Value as SjValue;

use super::{
    V2CallChain, V2EgressDecision, V2EgressHook, V2EgressOutcome, V2HaltReason, V2HookFailure, V2HookPhase,
    V2IngressOutcome,
};

impl V2CallChain {
    // -----------------------------------------------------------------------
    // Egress
    // -----------------------------------------------------------------------

    /// Run all egress hooks in ascending declared-position order.
    ///
    /// Never fails.  Gate errors and fire decisions halt the chain immediately.
    /// Transform errors are contained and the prior result carries forward.
    ///
    /// `ingress_outcome` delivers each concern's ingress-recorded state to its
    /// own egress hook, and communicates which concerns' ingress hooks failed.
    pub fn run_egress(&self, tool_name: &str, result: SjValue, ingress_outcome: &V2IngressOutcome) -> V2EgressOutcome {
        let mut current = result;
        let mut failures: Vec<V2HookFailure> = Vec::new();

        for (name, hook) in &self.egress_chain {
            // Rules 3+4: if ingress failed for this concern, apply containment.
            if ingress_outcome.failed_concerns.contains(name.as_str()) {
                if self.gating_concerns.contains(name.as_str()) {
                    // Rule 4: failed ingress on a gating concern halts fail-closed.
                    return V2EgressOutcome {
                        result: current,
                        halt: V2HaltReason::GateFailed(name.clone()),
                        failures,
                    };
                }
                // Rule 3: non-gating concern — skip its egress hook entirely.
                continue;
            }

            let concern_state = ingress_outcome.state.get(name.as_str());

            match hook {
                V2EgressHook::Transform(f) => {
                    // Rule 1: a transform that returns Err is contained.
                    match f(tool_name, current.clone(), concern_state) {
                        Ok(new_result) => current = new_result,
                        Err(e) => {
                            failures.push(V2HookFailure {
                                concern_name: name.clone(),
                                phase: V2HookPhase::Egress,
                                error_description: e.to_string(),
                            });
                            // Result unchanged; chain continues.
                        }
                    }
                }
                V2EgressHook::Gate(f) => {
                    // Rule 2: a gate that returns Err halts fail-closed.
                    match f(tool_name, current.clone(), concern_state) {
                        Ok(V2EgressDecision::Pass(new_result)) => current = new_result,
                        Ok(V2EgressDecision::Halt(halt_result)) => {
                            return V2EgressOutcome {
                                result: halt_result,
                                halt: V2HaltReason::GateFired(name.clone()),
                                failures,
                            };
                        }
                        Err(e) => {
                            failures.push(V2HookFailure {
                                concern_name: name.clone(),
                                phase: V2HookPhase::Egress,
                                error_description: e.to_string(),
                            });
                            return V2EgressOutcome {
                                result: current,
                                halt: V2HaltReason::GateFailed(name.clone()),
                                failures,
                            };
                        }
                    }
                }
            }
        }

        V2EgressOutcome {
            result: current,
            halt: V2HaltReason::None,
            failures,
        }
    }
}
