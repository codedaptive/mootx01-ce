use crate::migration_orchestration::PlanInput;

pub(in crate::migration_live) fn plan(name: &str) -> PlanInput {
    PlanInput {
        name: name.to_string(),
        room: "study".to_string(),
        lattice_code: "0".to_string(),
        embedding_model_id: "test-v1".to_string(),
        sensitivity: 0,
    }
}
