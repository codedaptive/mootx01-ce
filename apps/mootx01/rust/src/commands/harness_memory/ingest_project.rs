use super::*;

pub(super) fn ingest_project(
    daemon: &dyn DaemonHttp,
    port: u16,
    project_slug: &str,
    memory_dir: &Path,
) -> IngestResult {
    let mut result = IngestResult {
        filed: 0,
        matched: 0,
        discarded_indexes: 0,
        removed: 0,
        skipped: 0,
        skip_reasons: Vec::new(),
    };

    let entries = match fs::read_dir(memory_dir) {
        Ok(e) => e,
        Err(err) => {
            result.skip_reasons.push(format!("  fail {}: Could not read directory: {err}", memory_dir.display()));
            result.skipped += 1;
            return result;
        }
    };

    let mut files_to_process: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            !is_hidden_or_traversal(path.file_name().and_then(|n| n.to_str()).unwrap_or(""))
        })
        .collect();
    files_to_process.sort();

    for file_path in &files_to_process {
        let fname = file_path.file_name().and_then(|n| n.to_str()).unwrap_or("");

        let raw = match fs::read_to_string(file_path) {
            Ok(c) => c,
            Err(e) => {
                result.skip_reasons.push(format!("  fail {fname}: Could not read file: {e}"));
                result.skipped += 1;
                continue;
            }
        };
        let (memory_id, content) = front_matter_strip(&raw);

        if memory_id.is_none()
            && memory_kind(fname) == "list"
            && front_matter_strip_field(&content, FRONT_MATTER_GENERATED_INDEX_KEY).0.as_deref() == Some("true")
        {
            if let Err(e) = fs::remove_file(file_path) {
                eprintln!(
                    "  {}: regenerated index discarded but source delete failed: {e} (remove manually)",
                    file_path.display()
                );
            }
            result.discarded_indexes += 1;
            result.removed += 1;
            continue;
        }

        let event_time = match fs::metadata(file_path)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| unix_secs_to_iso8601(d.as_secs()))
        {
            Some(t) => t,
            None => now_iso8601(),
        };

        let location = format!("harness-import/{project_slug}/{fname}");
        let kind = memory_kind(fname);

        let file_action = match determine_ingest_action(daemon, port, memory_id.as_deref(), project_slug, fname, &content) {
            Ok(action) => action,
            Err(e) => {
                let id = memory_id.as_deref().unwrap_or_default();
                result.skip_reasons.push(format!("  fail {fname}: Estate lookup failed for {id}: {e}"));
                result.skipped += 1;
                continue;
            }
        };

        if let IngestAction::Matched(ref id) = file_action {
            if let Err(e) = fs::remove_file(file_path) {
                eprintln!(
                    "  {}: matched estate row {id} but source delete failed: {e} (remove manually)",
                    file_path.display()
                );
            }
            result.matched += 1;
            result.removed += 1;
            continue;
        }

        let subject = extract_subject(&content, fname);
        let file_result = match file_action {
            IngestAction::CreateFresh => {
                estate_file(daemon, port, &location, &content, &subject, &event_time, kind)
            }
            IngestAction::Replace(ref row_location) => {
                estate_file(daemon, port, row_location, &content, &subject, &event_time, kind)
            }
            IngestAction::Matched(_) => unreachable!("matched files are handled above"),
        };

        match file_result {
            Ok(()) => {
                if let Err(e) = fs::remove_file(file_path) {
                    eprintln!(
                        "  {}: filed to estate but source delete failed: {e} (remove manually)",
                        file_path.display()
                    );
                }
                result.filed += 1;
                result.removed += 1;
            }
            Err(e) => {
                result.skip_reasons.push(format!("  fail {fname}: Estate write failed: {e}"));
                result.skipped += 1;
            }
        }
    }

    if result.removed == files_to_process.len() && !files_to_process.is_empty() {
        fs::remove_dir(memory_dir).ok();
    }

    result
}
