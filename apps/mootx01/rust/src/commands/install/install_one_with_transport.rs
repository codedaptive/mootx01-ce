use std::path::{Path, PathBuf};

use crate::cli::Location;
use crate::core::clients::{ConfigFormat, McpClient, SERVER_NAME};
use crate::core::{depth, merge};

pub(super) fn install_one_with_transport(
    client: &McpClient,
    home: &Path,
    binary_path: &str,
    daemon_url: &str,
    location: Location,
    direct_stdio: bool,
    vault_off: bool,
) -> Result<Option<PathBuf>, merge::MergeError> {
    let Some(mut config) = client.config_path(home) else {
        println!(
            "  skipping {} (not available on this platform)",
            client.display_name
        );
        return Ok(None);
    };
    // §4.2 --location local: project-scoped .mcp.json for Claude Code.
    if location == Location::Local && client.id == "claude-code" {
        config = PathBuf::from(".mcp.json");
    }

    match client.format {
        ConfigFormat::Json => {
            depth::backup_existing(&config)?;
            let entry = if direct_stdio {
                merge::direct_stdio_entry_for(client, binary_path, vault_off)
            } else {
                merge::entry_for(client, binary_path, daemon_url)
            };
            merge::merge_into_json_config(&config, client.json_servers_key(), SERVER_NAME, entry)?;
            Ok(Some(config))
        }
        ConfigFormat::Toml => {
            depth::backup_existing(&config)?;
            if direct_stdio {
                merge::merge_into_toml_stdio_config(
                    &config,
                    SERVER_NAME,
                    binary_path,
                    vault_off,
                )?;
            } else {
                merge::merge_into_toml_config(
                    &config,
                    client,
                    SERVER_NAME,
                    binary_path,
                    daemon_url,
                )?;
            }
            Ok(Some(config))
        }
        ConfigFormat::Yaml => {
            if client.id == "continue" {
                depth::backup_existing(&config)?;
                if direct_stdio {
                    merge::write_continue_stdio_yaml(&config, binary_path, vault_off)?;
                } else {
                    merge::write_continue_yaml(&config, binary_path, Some(daemon_url))?;
                }
                Ok(Some(config))
            } else {
                // Hermes' shared config.yaml: line-based block merge under
                // `mcp_servers:` (schema verified against the real
                // hermes-agent example).
                depth::backup_existing(&config)?;
                if direct_stdio {
                    merge::merge_into_hermes_stdio_yaml(
                        &config,
                        SERVER_NAME,
                        binary_path,
                        vault_off,
                    )?;
                } else {
                    merge::merge_into_hermes_yaml(&config, SERVER_NAME, daemon_url)?;
                }
                Ok(Some(config))
            }
        }
    }
}
