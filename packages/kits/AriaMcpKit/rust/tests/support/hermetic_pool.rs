use crate::scratch::ScratchDir;

pub fn hermetic_pool_paths() -> (ScratchDir, std::path::PathBuf, std::path::PathBuf) {
    let scratch = ScratchDir::new("mootx01-testpool");
    let pool_dir = scratch.join("pool");
    std::fs::create_dir_all(&pool_dir).unwrap();
    let artifact = scratch.join("WordClassTable.json");
    (scratch, pool_dir, artifact)
}
