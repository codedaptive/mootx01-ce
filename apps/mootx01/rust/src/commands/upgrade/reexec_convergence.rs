use super::*;

/// Re-execute `binary` with `--converge-only` (`convergence_child_command`),
/// distinguishing launch failures from the exit status of a child that
/// actually ran.
///
/// stdout/stderr are inherited so the child's progress appears inline as one
/// continuous transcript; stdout is flushed first because it is block-buffered
/// whenever it is not a TTY, which would otherwise place this process's lines
/// after the child's.
pub(super) fn reexec_convergence(binary: &std::path::Path, db: Option<&str>, no_restart: bool, agents_held: bool,
                      payload: &std::path::Path) -> ReexecOutcome {
    use std::io::Write;
    let mut child = convergence_child_command(binary, db, no_restart, agents_held, payload);
    let _ = std::io::stdout().flush();
    match child.status() {
        Ok(status) if status.success() => ReexecOutcome::Converged,
        Ok(status) => ReexecOutcome::ChildFailed(status),
        Err(cause) => ReexecOutcome::Unlaunchable(StepCause::owner_display(cause)),
    }
}
