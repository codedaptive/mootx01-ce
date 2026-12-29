// codechi:test zit
use super::*;

const BUDGET: &str = "prompt exceeds shaped input-token budget";
const CONTEXT: &str = "prompt exceeds token context including output reserve";
const SHAPE: &str = "prompt exceeds the fixed prefill shape";

fn bounds(maximum_input_tokens: Option<usize>, prefill_tokens: usize) -> PromptBounds {
    PromptBounds { maximum_input_tokens, maximum_tokens: 20, maximum_new_tokens: 9, prefill_tokens }
}

#[test]
fn prompt_refusal_checks_budget_then_context_then_shape() {
    let rows: [(&str, usize, PromptBounds, Option<&str>); 10] = [
        ("inside every bound", 6, bounds(Some(8), 8), None),
        ("at every bound", 8, bounds(Some(8), 8), None),
        ("no shaped budget, at the context bound", 10, bounds(None, 12), None),
        ("past the shaped budget", 7, bounds(Some(6), 8), Some(BUDGET)),
        ("past the budget and the context: budget first", 11, bounds(Some(6), 12), Some(BUDGET)),
        ("empty prompt", 0, bounds(None, 8), Some(CONTEXT)),
        ("one past MAX less the output and one", 11, bounds(None, 12), Some(CONTEXT)),
        ("past the context and the shape: context first", 11, bounds(None, 8), Some(CONTEXT)),
        ("past the fixed prefill shape", 9, bounds(None, 8), Some(SHAPE)),
        ("past the shape inside the budget", 9, bounds(Some(9), 8), Some(SHAPE)),
    ];
    for (name, length, bounds, expected) in rows {
        assert_eq!(prompt_refusal(length, &bounds), expected, "{name}");
    }
}
