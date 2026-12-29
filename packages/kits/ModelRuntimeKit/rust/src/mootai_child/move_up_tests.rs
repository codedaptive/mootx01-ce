// codechi:test zut
use crate::ModelComputeUnit::{Cpu, Gpu, NeuralEngine};
use super::move_up::move_up;

#[test]
fn move_up_rows() {
    for (unit, requested, gpu_first, expected) in [
        (NeuralEngine, None, false, Some(None)),
        (NeuralEngine, None, true, None),
        (Gpu, None, false, Some(Some(Gpu))),
        (NeuralEngine, Some(Gpu), false, None),
        (Gpu, Some(Gpu), false, Some(Some(Gpu))),
        (Cpu, Some(Gpu), false, Some(Some(Cpu))),
        (Gpu, Some(Cpu), false, None),
        (NeuralEngine, Some(Cpu), false, None),
        (Cpu, Some(Cpu), false, Some(Some(Cpu))),
        (Gpu, Some(Gpu), true, Some(Some(Gpu))),
    ] {
        assert_eq!(move_up(unit, requested, gpu_first), expected, "{unit:?} {requested:?} {gpu_first}");
    }
}
