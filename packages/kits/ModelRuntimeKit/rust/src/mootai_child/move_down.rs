use crate::ModelComputeUnit;

pub(crate) fn move_down(died_on: Option<ModelComputeUnit>, start_unit: Option<ModelComputeUnit>, gpu_first: bool)
    -> Option<ModelComputeUnit> {
    died_unit(died_on, start_unit, gpu_first).unit_below()
}

pub(super) fn died_unit(died_on: Option<ModelComputeUnit>, start_unit: Option<ModelComputeUnit>, gpu_first: bool)
    -> ModelComputeUnit {
    died_on.or(start_unit).unwrap_or(if gpu_first { ModelComputeUnit::Gpu } else { ModelComputeUnit::NeuralEngine })
}

#[cfg(test)]
mod tests {
    use crate::ModelComputeUnit::{self, Cpu, Gpu, NeuralEngine};
    use super::move_down;

    #[test]
    fn move_down_and_unit_below_rows() {
        let rows: [(Option<ModelComputeUnit>, Option<ModelComputeUnit>, bool, Option<ModelComputeUnit>); 8] = [
            (None, None, false, Some(Gpu)),
            (None, None, true, Some(Cpu)),
            (None, Some(Gpu), false, Some(Cpu)),
            (None, Some(Cpu), false, None),
            (Some(NeuralEngine), None, false, Some(Gpu)),
            (Some(Gpu), None, false, Some(Cpu)),
            (Some(Cpu), None, false, None),
            (Some(NeuralEngine), Some(Cpu), true, Some(Gpu)),
        ];
        for (died_on, start_unit, gpu_first, next) in rows {
            assert_eq!(move_down(died_on, start_unit, gpu_first), next, "{died_on:?} {start_unit:?} {gpu_first}");
        }
        for (unit, below) in [(NeuralEngine, Some(Gpu)), (Gpu, Some(Cpu)), (Cpu, None)] {
            assert_eq!(unit.unit_below(), below, "{unit:?}");
        }
    }
}
