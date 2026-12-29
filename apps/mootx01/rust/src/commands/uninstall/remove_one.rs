use std::path::Path;

use crate::cli::Location;
use crate::core::clients::{ConfigFormat, McpClient, SERVER_NAME};
use crate::core::{depth, merge};

use super::config_paths;

pub(super) fn remove_one(
    client: &McpClient,
    home: &Path,
    location: Option<Location>,
) -> Result<bool, merge::MergeError> {
    let mut removed = false;
    for config in config_paths(client, home, location) {
        removed |= remove_from_config(client, &config)?;
    }
    Ok(removed)
}

fn remove_from_config(client: &McpClient, config: &Path) -> Result<bool, merge::MergeError> {
    match client.format {
        ConfigFormat::Json => {
            if !config.exists() {
                return Ok(false);
            }
            // ownership-aware — a Foreign entry (env override,
            // e.g. a development rig) is reported and left untouched rather
            // than silently removed.
            match merge::remove_from_json_config_owned(config, client.json_servers_key(), SERVER_NAME)? {
                merge::JsonOwnershipOutcome::NotPresent => Ok(false),
                merge::JsonOwnershipOutcome::Removed => Ok(true),
                merge::JsonOwnershipOutcome::RetainedForeign { reason, path } => {
                    println!(
                        "  ⚠ {}: a non-default mootx01 entry at {} ({reason}) was left untouched — remove it by hand if intended",
                        client.display_name,
                        path.display()
                    );
                    Ok(false)
                }
            }
        }
        ConfigFormat::Toml => {
            if !config.exists() {
                return Ok(false);
            }
            depth::backup_existing(config)?;
            merge::remove_from_toml_config(config, SERVER_NAME)
        }
        ConfigFormat::Yaml => {
            if client.id == "continue" {
                // Per-server file: backing up preserves it, then delete.
                if !config.exists() {
                    return Ok(false);
                }
                depth::backup_existing(config)?;
                std::fs::remove_file(config)?;
                Ok(true)
            } else {
                // Hermes' shared config.yaml: remove our block only.
                if !config.exists() {
                    return Ok(false);
                }
                depth::backup_existing(config)?;
                merge::remove_from_hermes_yaml(config, SERVER_NAME)
            }
        }
    }
}
