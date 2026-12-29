// generate_job_id.rs: `generate_job_id`, a fresh QueueKit job id.

/// A fresh 32-hex-character job id with no hyphens, the QueueKit job id shape.
pub(super) fn generate_job_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}
