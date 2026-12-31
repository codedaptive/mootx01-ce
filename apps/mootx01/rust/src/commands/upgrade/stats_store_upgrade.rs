use std::io::Write;
use std::path::Path;

use moot_product_identity::{paths, settings};
use observer_sink_schema_migrations::{StatsStoreUpgrade, StatsStoreUpgradeError};
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, SchemaUpgradeAdmission};

use super::{UpgradeFailure, UpgradeResult};

pub(super) fn stats_store_upgrade(
    stats: impl FnOnce() -> bool,
    estates: impl FnOnce() -> Option<UpgradeResult>,
) -> Option<UpgradeResult> {
    let stats_ok = stats();
    match estates() {
        Some(Ok(())) if !stats_ok => Some(Err(UpgradeFailure::StatsStore)),
        result => result,
    }
}

pub(super) fn upgrade_stats_store_step(config_dir: &Path, out: &mut dyn Write) -> bool {
    upgrade_stats_store_with(
        config_dir,
        settings::load(config_dir).daemon_stats_store,
        out,
        observer_sink_schema_migrations::upgrade_stats_store,
    )
}

fn upgrade_stats_store_with(
    config_dir: &Path,
    configured_path: Option<String>,
    out: &mut dyn Write,
    upgrade: impl FnOnce(&str, Option<&SchemaUpgradeAdmission>) -> Result<StatsStoreUpgrade, StatsStoreUpgradeError>,
) -> bool {
    let path = configured_path.unwrap_or_else(|| paths::daemon_stats_store_default(config_dir));
    let admission = mint_schema_upgrade_admission();
    match upgrade(&path, Some(&admission)) {
        Ok(StatsStoreUpgrade { from_version, to_version }) => {
            if from_version != to_version {
                let _ = writeln!(out, "  ✓ stats store: ObserverSink {from_version} → {to_version}");
            }
            true
        }
        Err(error) => {
            let _ = writeln!(out, "  ✗ stats store: {error}");
            false
        }
    }
}

#[cfg(test)]
#[path = "stats_store_upgrade_tests.rs"]
mod tests;
