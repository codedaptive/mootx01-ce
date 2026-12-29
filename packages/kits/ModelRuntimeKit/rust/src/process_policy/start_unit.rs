use std::sync::Mutex;
use crate::ModelComputeUnit;

static START_UNIT: Mutex<Option<ModelComputeUnit>> = Mutex::new(None);

pub fn start_unit() -> Option<ModelComputeUnit> {
    *START_UNIT.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn set_start_unit(unit: Option<ModelComputeUnit>) {
    *START_UNIT.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = unit;
}

pub fn starting_unit(preferring: ModelComputeUnit, start_unit: Option<ModelComputeUnit>) -> ModelComputeUnit {
    start_unit.map_or(preferring, |floor| preferring.max(floor))
}

pub(crate) fn start_unit_reason(placed_on: Option<ModelComputeUnit>, start_unit: Option<ModelComputeUnit>) -> Option<String> {
    let unit = placed_on.filter(|unit| start_unit.is_some() && *unit != ModelComputeUnit::NeuralEngine)?;
    Some(format!("started on the {} (--start-unit)", unit.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::GPU_FIRST_TEST_LOCK;
    use ModelComputeUnit::*;

    #[test]
    fn the_start_unit_floors_the_preferred_unit() {
        let rows = [
            (NeuralEngine, None, NeuralEngine),
            (NeuralEngine, Some(Gpu), Gpu),
            (NeuralEngine, Some(Cpu), Cpu),
            (Gpu, Some(NeuralEngine), Gpu),
            (Cpu, Some(Gpu), Cpu),
            (Gpu, Some(Cpu), Cpu),
        ];
        for (preferring, start, expected) in rows {
            assert_eq!(starting_unit(preferring, start), expected, "{preferring:?} {start:?}");
        }
        let _guard = GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        assert_eq!(start_unit(), None);
        set_start_unit(Some(Cpu));
        let set = start_unit();
        set_start_unit(None);
        assert_eq!(set, Some(Cpu));
    }

    #[test]
    fn the_start_unit_reason_names_the_placed_unit() {
        let rows = [
            (Some(Gpu), Some(Gpu), Some("started on the gpu (--start-unit)")),
            (Some(Cpu), Some(Gpu), Some("started on the cpu (--start-unit)")),
            (Some(NeuralEngine), Some(Gpu), None),
            (Some(Cpu), None, None),
            (None, Some(Cpu), None),
        ];
        for (placed_on, start, expected) in rows {
            assert_eq!(start_unit_reason(placed_on, start).as_deref(), expected, "{placed_on:?} {start:?}");
        }
    }
}
