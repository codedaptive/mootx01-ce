use super::*;
use crate::commands::read_answer_line::read_answer_line;
use crate::core::prompt_answer::PromptAnswer;
use std::io::BufRead;

pub(super) fn run_ingest_sweep(
    daemon: &dyn DaemonHttp,
    port: u16,
    claude_dir: &Path,
    ingest_all: bool,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) {
    let projects = scan_projects(claude_dir);
    if projects.is_empty() {
        let _ = writeln!(out, "No existing project memories found — nothing to ingest.");
        return;
    }

    let _ = writeln!(out, "Found memories to ingest:");
    for (slug, files) in &projects {
        let _ = writeln!(out, "  {slug}: {} file(s)", files.len());
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "Note: existing project memories will be MOVED into the estate (source files");
    let _ = writeln!(out, "removed after confirmed writes). Estate machinery grades claims over time;");
    let _ = writeln!(out, "old secrets should be withdrawn or re-filed restricted after ingest.");
    let _ = writeln!(out);

    let mut carried = ingest_all;
    let mut declined = 0;
    let mut totals = IngestResult {
        filed: 0,
        matched: 0,
        discarded_indexes: 0,
        removed: 0,
        skipped: 0,
        skip_reasons: Vec::new(),
    };

    for (slug, files) in &projects {
        let (step, next) = SweepStep::decide(carried, || {
            let _ = write!(out, "  Ingest {} file(s) from '{slug}'? [y/N/all] ", files.len());
            let _ = out.flush();
            PromptAnswer::sweep(&read_answer_line(&mut &mut *input))
        });
        carried = next;
        if step == SweepStep::Skip {
            let _ = writeln!(out, "  Skipped '{slug}'");
            declined += files.len();
            continue;
        }

        let r = ingest_project(daemon, port, slug, &project_memory_dir(claude_dir, slug));
        for line in &r.skip_reasons {
            let _ = writeln!(out, "{line}");
        }
        let _ = writeln!(out, "  {slug}: {}", summary(&r));
        totals.filed += r.filed;
        totals.matched += r.matched;
        totals.discarded_indexes += r.discarded_indexes;
        totals.removed += r.removed;
        totals.skipped += r.skipped;
    }

    let _ = writeln!(out);
    let _ = writeln!(out, "Ingest complete: {}; declined {declined}", summary(&totals));
}

fn summary(r: &IngestResult) -> String {
    format!(
        "filed {}, matched {}, discarded indexes {}, removed {}, skipped {}",
        r.filed, r.matched, r.discarded_indexes, r.removed, r.skipped
    )
}
