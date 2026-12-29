//! `ContainerVectorRow`: one container returned by `nearest_containers`.

#[derive(Debug, Clone, PartialEq)]
pub struct ContainerVectorRow {
    pub node_id: String,
    pub coefficients: Vec<f32>,
    pub score: f32,
}
