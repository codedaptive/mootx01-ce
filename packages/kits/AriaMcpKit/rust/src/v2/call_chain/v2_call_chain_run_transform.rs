use serving_lib::JsonValue;

use super::{V2CallChain, V2HookFailure, V2HookPhase, V2TransformOutcome};

impl V2CallChain {
    // -----------------------------------------------------------------------
    // Transform (pre-decode)
    // -----------------------------------------------------------------------

    /// Run all pre-decode transform hooks in ascending declared-position order.
    ///
    /// Never fails.  Errors from hooks are contained and recorded; the prior
    /// arguments carry forward on error.
    pub fn run_transform(&self, tool_name: &str, arguments: JsonValue) -> V2TransformOutcome {
        let mut current = arguments;
        let mut failures: Vec<V2HookFailure> = Vec::new();

        for (name, hook) in &self.transform_chain {
            match hook(tool_name, current.clone()) {
                Ok(new_args) => {
                    current = new_args;
                }
                Err(e) => {
                    failures.push(V2HookFailure {
                        concern_name: name.clone(),
                        phase: V2HookPhase::Transform,
                        error_description: e.to_string(),
                    });
                    // Arguments unchanged; chain continues.
                }
            }
        }

        V2TransformOutcome {
            arguments: current,
            failures,
        }
    }
}
