use aria_mcp::estate_host::{EstateHostConfig, EstateHostOwnership, GovernorPoolPaths};

use crate::scratch;
use scratch::ScratchDir;

pub fn hermetic_config(ownership: EstateHostOwnership) -> (ScratchDir, EstateHostConfig) {
    let pool = ScratchDir::new("estate-host-pool");
    let mut config = EstateHostConfig::new(ownership, 0);
    config.pool_paths = Some(GovernorPoolPaths {
        dir: pool.path().to_path_buf(),
        table_artifact: pool.join("WordClassTable.json"),
    });
    config.settings_directory = Some(pool.path().to_path_buf());
    (pool, config)
}
