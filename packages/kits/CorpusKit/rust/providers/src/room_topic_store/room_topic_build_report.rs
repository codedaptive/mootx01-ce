//! `RoomTopicBuildReport`.

#[derive(Clone, Debug)]
pub struct RoomTopicBuildReport {
    pub requested: usize, pub covered: usize, pub old_generation: Option<String>,
    pub new_generation: Option<String>, pub completed: bool, pub reason: Option<String>,
    pub rank: usize, pub iterations: usize,
    /// sqrt(SSE / (source count * vocabulary size)).
    pub reconstruction_error: f32,
}
