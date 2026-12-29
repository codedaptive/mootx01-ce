//! `CentroidVectorContribution`: one source row of a container centroid.

#[derive(Debug, Clone, PartialEq)]
pub struct CentroidVectorContribution {
    pub item_id: String, pub model_id: String, pub model_version: String, pub generation: i64,
    pub space_id: String, pub content_version: Option<String>, pub coefficients: Vec<f32>, pub vector_index: i64,
}
