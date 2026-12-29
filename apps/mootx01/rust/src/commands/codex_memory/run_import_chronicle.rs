use super::*;
use crate::commands::read_answer_line::read_answer_line;
use crate::core::prompt_answer::PromptAnswer;

/// Chronicle Markdown importer.
pub fn run_import_chronicle(yes: bool) -> ExitCode {
    use sha2::{Digest, Sha256};

    let home = home_dir();
    let codex_home = resolve_codex_home(&home);
    let chronicle_root = codex_home.join("memories_extensions").join("chronicle");

    // Walk for .md files sorted by path (skip hidden, skip symlinks).
    let files = walk_markdown_files(&chronicle_root);
    if files.is_empty() {
        println!("No Chronicle-generated Markdown found at {}.", chronicle_root.display());
        return ExitCode::SUCCESS;
    }

    if !yes {
        print!("Import {} Chronicle Markdown file(s) into MOOTx01? [y/N] ", files.len());
        let _ = std::io::stdout().flush();
        let line = read_answer_line(&mut std::io::stdin().lock());
        if PromptAnswer::yes_no(&line) != PromptAnswer::Yes {
            println!("Aborted.");
            return ExitCode::FAILURE;
        }
    }

    let port = crate::core::daemon_client::resolved_port();
    let daemon = crate::commands::harness_memory::LiveDaemon;
    // Bring the DaemonHttp trait into scope for the alive() method call.
    use crate::commands::harness_memory::DaemonHttp;
    if !daemon.alive(port) {
        println!("MOOTx01 daemon is not reachable on port {port}; no files were imported.");
        return ExitCode::FAILURE;
    }

    // Load dedup index from ~/.mootx01/codex-memory/chronicle-index.json.
    // Schema: { "hashes": { "relative_path": "sha256_hex" } }
    let index_path = home.join(".mootx01").join("codex-memory").join("chronicle-index.json");
    let mut index: ChronicleIndex = fs::read(&index_path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default();

    let mut imported = 0usize;
    let mut duplicates = 0usize;
    let mut failed = 0usize;

    // Resolve chronicle root to a canonical path for relative-path derivation.
    let root_canonical = chronicle_root.canonicalize().unwrap_or(chronicle_root.clone());

    for file in &files {
        let data = match fs::read(file) {
            Ok(d) => d,
            Err(_) => { failed += 1; continue; }
        };
        let body = match String::from_utf8(data.clone()) {
            Ok(s) => s,
            Err(_) => { failed += 1; continue; }
        };

        let digest = {
            let mut hasher = Sha256::new();
            hasher.update(&data);
            format!("{:x}", hasher.finalize())
        };

        if index.hashes.values().any(|h| h == &digest) {
            duplicates += 1;
            continue;
        }

        // Guards that the canonical file path is actually inside the root.
        // A TOCTOU move between walk and read could produce a path outside the root;
        // filing such a path under a wrong location would corrupt the dedup index.
        //
        // Uses Path::strip_prefix (component-aware), not string prefix matching:
        // on Windows PathBuf::to_string_lossy() yields '\'-separated paths, so a
        // hardcoded '/' separator would never match. See relative_chronicle_path's tests.
        let file_canonical = file.canonicalize().unwrap_or(file.clone());
        let Some(relative) = relative_chronicle_path(&root_canonical, &file_canonical) else {
            failed += 1;
            continue;
        };

        let provenance = format!(
            "MOOTx01 import provenance:\n\
             - source: Codex Chronicle generated Markdown\n\
             - source_path: {relative}\n\
             - source_sha256: {digest}\n\
             - confirmation: unconfirmed\n\
             \n\
             {body}"
        );

        // Subject uses the shared harness_memory extractor.
        let subject = crate::commands::harness_memory::extract_subject(&provenance, &relative);

        let event_time = file
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .map(system_time_to_iso8601)
            .unwrap_or_else(|| utc_now_iso8601());

        let location = format!("codex-chronicle/{relative}");
        match chronicle_estate_file(
            &daemon, port, &location, &provenance, &subject, &event_time, "document",
        ) {
            Ok(()) => {
                index.hashes.insert(relative, digest);
                imported += 1;
            }
            Err(_) => {
                failed += 1;
            }
        }
    }

    // Write index atomically; set permissions 0o600 on Unix.
    write_chronicle_index(&index_path, &index);

    println!("Chronicle import: imported {imported}, duplicate {duplicates}, failed {failed}.");
    println!("CODEX_HOME was read only; Chronicle screenshots and temporary capture data were not accessed.");

    if failed > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
