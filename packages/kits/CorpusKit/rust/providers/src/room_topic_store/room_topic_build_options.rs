//! `RoomTopicBuildOptions` and its defaults.

#[derive(Clone, Debug)]
pub struct RoomTopicBuildOptions {
    pub rank: usize, pub max_iterations: usize, pub seed: u64,
    pub max_documents: usize, pub max_cells: usize, pub minimum_sources: usize,
}
impl Default for RoomTopicBuildOptions {
    fn default() -> Self { Self { rank: 32, max_iterations: 100, seed: 0xDEADBEEFCAFEBABE,
        max_documents: 10_000_000, max_cells: 2_000_000, minimum_sources: 3 } }
}
