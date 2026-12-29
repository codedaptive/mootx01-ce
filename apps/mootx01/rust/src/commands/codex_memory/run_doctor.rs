use super::*;

pub fn run_doctor() -> ExitCode {
    use persistence_kit::estate_migration as migration;

    let home = home_dir();
    let codex_home = resolve_codex_home(&home);
    let config_path = codex_home.join("config.toml");
    let codex_text = fs::read_to_string(&config_path).unwrap_or_default();

    // Binary version.
    println!("mootx01 codex-memory doctor");
    println!("─────────────────────────────────");
    println!("Binary: {}", env!("CARGO_PKG_VERSION"));

    // Codex plugin/client detection via the client registry.
    let codex_client = crate::core::clients::supported()
        .into_iter()
        .find(|c| c.id == "codex");
    let codex_detected = codex_client.as_ref().map_or(false, |c| c.detected(&home));
    println!("Codex plugin: {}", if codex_detected { "enabled" } else { "not enabled" });

    // MCP ownership: a four-way branch.
    // `detected` = plugin-style install present; `wired` = direct mcp_servers entry present.
    let codex_wired = codex_client.as_ref().map_or(false, |c| c.wired(&home));
    match (codex_detected, codex_wired) {
        (true, true) => {
            println!("MCP ownership: \u{26a0} duplicate plugin + direct [mcp_servers.mootx01]");
            println!("  Run `mootx01 install --target codex --mode plugin` to remove an installer-owned default duplicate.");
        }
        (true, false) => println!("MCP ownership: plugin-owned"),
        (false, true) => println!("MCP ownership: direct config"),
        (false, false) => println!("MCP ownership: not wired"),
    }

    // Native memory settings: read ~/.codex/config.toml with the hand-rolled
    // line scanner (`toml_value`).
    let managed_keys = [
        ("features", "memories"),
        ("memories", "generate_memories"),
        ("memories", "use_memories"),
    ];
    for (table, key) in &managed_keys {
        let val = toml_value(&codex_text, table, key)
            .map(|v| v.to_string())
            .unwrap_or_else(|| "default".to_string());
        println!("Native {table}.{key}: {val}");
    }

    // Chronicle: count .md files under CODEX_HOME/memories_extensions/chronicle/.
    let chronicle_root = codex_home.join("memories_extensions").join("chronicle");
    let exists = chronicle_root.exists();
    let count = if exists { walk_markdown_files(&chronicle_root).len() } else { 0 };
    if exists {
        println!("Chronicle: available ({count} Markdown file(s))");
    } else {
        println!("Chronicle: not present");
    }
    println!("Chronicle policy: generated Markdown only; no screenshots; import is consent-gated and read-only toward CODEX_HOME");

    let estate_path = crate::core::estate_open::catalog(None)
        .ok()
        .map(|catalog| catalog.active().database_path());
    let posture = estate_path
        .as_deref()
        .map(migration::detect_estate_file_state)
        .unwrap_or(migration::EstateFileState::Absent);
    let posture_text = posture_text(posture);
    println!("Estate at rest: {posture_text}");

    // Count estate backup files (*.bak or files containing "backup" in name).
    let backup_count = if let Some(parent) = estate_path.as_deref().and_then(Path::parent) {
        fs::read_dir(parent)
            .map(|entries| {
                entries
                    .filter_map(|e| e.ok())
                    .filter(|e| {
                        let name = e.file_name().to_string_lossy().to_string();
                        name.contains("backup") || name.ends_with(".bak")
                    })
                    .count()
            })
            .unwrap_or(0)
    } else {
        0
    };
    println!("Estate backups detected: {backup_count}");

    ExitCode::SUCCESS
}
