use super::*;
use std::io::BufRead;

pub(super) fn offer_restore(
    daemon: &dyn DaemonHttp,
    port: u16,
    answers: &mut impl BufRead,
    out: &mut impl Write,
    restore_all: bool,
    yes: bool,
    no_restore: bool,
    claude_dir: &Path,
) -> io::Result<()> {
    writeln!(out)?;
    if !no_restore && !daemon.alive(port) {
        writeln!(out, "Note: daemon not reachable \u{2014} cannot offer estate restore.")?;
        return writeln!(out, "Estate memories remain in the estate and can be recalled with moot_memory_search.");
    }
    if !no_restore {
        writeln!(out, "Checking estate for memories to restore...")?;
    }
    if let Some(line) = restore_memories(daemon, port, answers, out, restore_all, yes, no_restore, claude_dir) {
        writeln!(out, "{line}")?;
    }
    Ok(())
}
