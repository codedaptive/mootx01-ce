use crate::run_resident_generation::run_resident_generation;
use model_runtime_kit::ResidentAdapterChoice;

#[test]
fn resident_generation_live() {
    run_resident_generation(ResidentAdapterChoice::Named);
}
