// container_centroid.rs: `ContainerCentroid`, a container's span-weighted sum.

#[derive(Debug, Clone, PartialEq)]
pub struct ContainerCentroid {
    pub node_id: String,
    pub model_id: String,
    pub generation: i64,
    pub sum: Vec<f32>,
    pub span_count: usize,
    pub distinct_source_count: usize,
}

impl ContainerCentroid {
    pub fn mean(&self) -> Vec<f32> {
        if self.span_count == 0 { return Vec::new(); }
        self.sum.iter().map(|value| value / self.span_count as f32).collect()
    }

    pub fn publishable(&self) -> bool { self.distinct_source_count >= 3 && self.span_count > 0 }
}
