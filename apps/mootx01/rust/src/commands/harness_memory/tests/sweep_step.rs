// codechi:test zit
use super::super::*;
use crate::core::prompt_answer::PromptAnswer;
use std::cell::Cell;

#[test]
fn sweep_step_decide() {
    let rows: [(&str, bool, &str, SweepStep, bool, bool); 5] = [
        ("carried all", true, "n", SweepStep::Ingest, true, false),
        ("all", false, "all", SweepStep::Ingest, true, true),
        ("y", false, "y", SweepStep::Ingest, false, true),
        ("n", false, "n", SweepStep::Skip, false, true),
        ("EOF", false, "", SweepStep::Skip, false, true),
    ];
    for (name, carried_all, text, step, next, prompted) in rows {
        let asked = Cell::new(false);
        let result = SweepStep::decide(carried_all, || {
            asked.set(true);
            PromptAnswer::sweep(text)
        });
        assert_eq!(result, (step, next), "{name}");
        assert_eq!(asked.get(), prompted, "{name}");
    }
}
