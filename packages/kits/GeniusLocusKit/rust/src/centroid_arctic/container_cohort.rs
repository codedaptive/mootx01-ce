// centroid_arctic/container_cohort.rs — one container's live Arctic cohort, built at query time.
pub(super) struct ContainerCohort {
    pub(super) source_ids: Vec<String>,
    pub(super) revision: String,
}
