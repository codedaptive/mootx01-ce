/// Whether this invocation converges the machine through the install routine.
/// `--backfill-only` and a transient estate do not: they run the estate
/// migration steps only (no required-model fetch, no plugin convergence, no
/// restart).
pub(crate) fn runs_install_routine(backfill_only: bool, transient: bool) -> bool {
    !(backfill_only || transient)
}
