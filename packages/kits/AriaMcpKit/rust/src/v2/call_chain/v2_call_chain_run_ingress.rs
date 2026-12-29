use std::collections::{HashMap, HashSet};

use serving_lib::JsonValue;

use super::{V2CallChain, V2HookFailure, V2HookPhase, V2IngressOutcome};

impl V2CallChain {
    // -----------------------------------------------------------------------
    // Ingress (record)
    // -----------------------------------------------------------------------

    /// Run all ingress (record) hooks in ascending declared-position order.
    ///
    /// Never fails.  Errors from hooks are contained and recorded.
    pub fn run_ingress(&self, tool_name: &str, arguments: JsonValue) -> V2IngressOutcome {
        let mut current = arguments;
        let mut state: HashMap<String, JsonValue> = HashMap::new();
        let mut failed_concerns: HashSet<String> = HashSet::new();
        let mut failures: Vec<V2HookFailure> = Vec::new();

        for (name, hook) in &self.ingress_chain {
            match hook(tool_name, current.clone()) {
                Ok((new_args, new_state)) => {
                    current = new_args;
                    if let Some(s) = new_state {
                        state.insert(name.clone(), s);
                    }
                }
                Err(e) => {
                    failed_concerns.insert(name.clone());
                    failures.push(V2HookFailure {
                        concern_name: name.clone(),
                        phase: V2HookPhase::Ingress,
                        error_description: e.to_string(),
                    });
                    // Arguments unchanged; no state recorded for this concern.
                }
            }
        }

        V2IngressOutcome {
            arguments: current,
            state,
            failed_concerns,
            failures,
        }
    }
}
