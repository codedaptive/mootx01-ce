/// One candidate plan's parameters, estate-free.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanInput {
    pub name: String,
    pub room: String,
    pub lattice_code: String,
    pub embedding_model_id: String,
    pub sensitivity: i64,
}
