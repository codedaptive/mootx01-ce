use persistence_kit::redact_postgres_secrets;

use crate::estate_registry::EstateRegistry;

use super::{redact_postgres_url, refresh_sqlite_manifest, sqlite_estate_path, RuntimeEstate, ServerConfig};

impl ServerConfig {
    /// Construct a server config over `estate`. Fails with an operator-facing
    /// message when the estate cannot be opened. SQLite posture refusals are checked
    /// before the directory is created and before the stamp is read.
    /// The manifest refresh checks the posture once more against the
    /// opened file (`refresh_sqlite_manifest`) and writes `estate.json` only for a
    /// new database, never under the frozen posture or in the pending state.
    pub fn for_estate(estate: RuntimeEstate) -> Result<Self, String> {
        let registry = match estate {
            RuntimeEstate::Postgresql { connection_string, opening } => {
                // EstateRegistry::new_postgres_with reads the estate manifest during
                // construction, so an unreachable or unusable PostgreSQL estate
                // fails at startup rather than on first tool call. The log line
                // identifies the server by host (`configured` when none can be
                // read), because the string may carry user:password@host or a
                // `password` query parameter. The registry already scrubs its open error;
                // it is scrubbed again here, so no form of the connection string
                // or its password reaches the startup message.
                eprintln!("aria-mcp: opening PostgreSQL estate at {}", redact_postgres_url(&connection_string));
                let reg = EstateRegistry::new_postgres_with(&connection_string, "aria-mcp-default", opening)
                    .map_err(|e| redact_postgres_secrets(&e, &connection_string))?;
                eprintln!("aria-mcp: PostgreSQL estate ready");
                reg
            }
            RuntimeEstate::Sqlite { record, opening, encryption_config } => {
                crate::estate_registry::require_config_posture(&record, &encryption_config)?;
                let frozen = crate::estate_posture::EstatePosture::from_process_environment().is_frozen();
                let path_text = sqlite_estate_path(&record, frozen)?;
                let open_config = crate::estate_registry::create_open_config(
                    &record.database_path(), encryption_config.clone(), opening.install_key_backup.as_ref(), frozen)?;
                eprintln!("aria-mcp: opening SQLite estate at {path_text:?}");
                let (reg, created) =
                    EstateRegistry::new_sqlite_with_created(&path_text, "aria-mcp-default", opening, open_config.clone())?;
                refresh_sqlite_manifest(&record, &open_config, frozen, created)?;
                eprintln!("aria-mcp: SQLite estate ready at {path_text:?}");
                reg
            }
            RuntimeEstate::InMemory { opening } => {
                eprintln!("aria-mcp: in-memory estate — exists only for this process");
                EstateRegistry::new_inmemory_with(opening)
            }
        };
        Ok(ServerConfig {
            registry,
            server_name: "ARIA_MCP_Rust".to_owned(),
            server_version: "0.1.0".to_owned(),
            // Derive build serial once at config construction so the
            // filesystem is not touched on every estate_ping call.
            build_serial: crate::build_serial::derive(),
            version_skew: String::new(),
            update_advisory: None,
            estate_hosts: Vec::new(),
            community_handler: None,
        })
    }

    /// Construct the default in-memory server: one in-memory estate as the
    /// default, no persistent storage. Preserved for tests that need a
    /// predictable in-memory estate regardless of the environment.
    pub fn default_inmemory() -> Self {
        ServerConfig {
            registry: EstateRegistry::new_inmemory(),
            server_name: "ARIA_MCP_Rust".to_owned(),
            server_version: "0.1.0".to_owned(),
            // Derive build serial once at config construction so the
            // filesystem is not touched on every estate_ping call.
            build_serial: crate::build_serial::derive(),
            version_skew: String::new(),
            update_advisory: None,
            estate_hosts: Vec::new(),
            community_handler: None,
        }
    }
}
