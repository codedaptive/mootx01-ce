use super::*;
use std::collections::BTreeMap;
use std::io::BufRead;

#[derive(Default)]
struct RestoreCounts {
    restored: usize,
    skipped: usize,
    failed: usize,
}

pub(super) fn restore_memories(
    daemon: &dyn DaemonHttp,
    port: u16,
    answers: &mut impl BufRead,
    out: &mut impl Write,
    restore_all: bool,
    yes: bool,
    no_restore: bool,
    claude_dir: &Path,
) -> Option<String> {
    if no_restore {
        writeln!(out, "  Restore skipped (--no-restore).").ok();
        return None;
    }
    let counts = match discover_restore_records(daemon, port) {
        Ok(records) => restore_records(&records, answers, out, restore_all || yes, claude_dir),
        Err(error) => {
            writeln!(out, "  ✗ estate memories could not be listed: {error}").ok();
            RestoreCounts { failed: 1, ..RestoreCounts::default() }
        }
    };
    Some(format!(
        "Restore complete: restored {}, skipped {}, failed {}",
        counts.restored, counts.skipped, counts.failed
    ))
}

fn restore_records(
    records: &[EstateRecord],
    answers: &mut impl BufRead,
    out: &mut impl Write,
    accept_all: bool,
    claude_dir: &Path,
) -> RestoreCounts {
    let mut counts = RestoreCounts::default();
    let mut projects: BTreeMap<String, Vec<(&EstateRecord, String)>> = BTreeMap::new();
    for record in records {
        match parse_restore_location(&record.location) {
            Some((slug, filename)) => projects.entry(slug).or_default().push((record, filename)),
            None => counts.skipped += 1,
        }
    }

    let mut restored_locations: Vec<String> = Vec::new();
    for (slug, group) in &projects {
        if !accept_all && !ask_restore_project(slug, group.len(), answers, out) {
            continue;
        }
        let dest_dir = project_memory_dir(claude_dir, slug);
        for (record, filename) in group {
            let dest = dest_dir.join(filename);
            if dest.exists() {
                counts.skipped += 1;
                continue;
            }
            let content = front_matter_inject(&record.content, &record.id);
            match fs::create_dir_all(&dest_dir).and_then(|()| fs::write(&dest, content.as_bytes())) {
                Ok(()) => {
                    counts.restored += 1;
                    restored_locations.push(record.location.clone());
                }
                Err(_) => counts.failed += 1,
            }
        }
    }

    regenerate_memory_index(claude_dir, &restored_locations);
    counts
}
