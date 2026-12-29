// centroid_arctic/container_build_report.rs — what a container-centroid fold or rebuild published, withheld and
// retired.
#[derive(Debug, Clone, PartialEq)]
pub struct ContainerBuildReport {
    pub published: usize,
    pub withheld: usize,
    pub retired: usize,
    pub model_id: String,
    pub span_generation: i64,
}
