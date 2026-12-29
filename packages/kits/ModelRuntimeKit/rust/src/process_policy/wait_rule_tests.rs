// codechi:test zit
use std::cell::Cell;
use crate::ModelComputeUnit::{Cpu, Gpu, NeuralEngine};
use super::EngineRefusalRule::{FallBack, Wait};
use super::{gpu_barred, note_if_waiting};

thread_local! {
    static NOTES: Cell<usize> = const { Cell::new(0) };
}

fn note_refusal() {
    NOTES.with(|notes| notes.set(notes.get() + 1));
}

#[test]
fn gpu_barred_bars_only_a_gpu_under_wait_after_a_refusal() {
    let rows = [
        ("wait, GPU, refused: barred", Wait, Gpu, true, true),
        ("wait, GPU, not refused: open", Wait, Gpu, false, false),
        ("fallback, GPU, refused: open", FallBack, Gpu, true, false),
        ("wait, engine, refused: open", Wait, NeuralEngine, true, false),
        ("wait, CPU, refused: open", Wait, Cpu, true, false),
    ];
    for (name, rule, unit, refused, barred) in rows {
        assert_eq!(gpu_barred(rule, unit, refused), barred, "{name}");
    }
}

#[test]
fn note_if_waiting_notes_only_under_wait() {
    let rows = [("wait: noted, stops", Wait, true, 1), ("fallback: not noted, walks on", FallBack, false, 0)];
    for (name, rule, stops, notes) in rows {
        NOTES.with(|cell| cell.set(0));
        assert_eq!(note_if_waiting(rule, note_refusal), stops, "{name}: result");
        assert_eq!(NOTES.with(Cell::get), notes, "{name}: notes");
    }
}
