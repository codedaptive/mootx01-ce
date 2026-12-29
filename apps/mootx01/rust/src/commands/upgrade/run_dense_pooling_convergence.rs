use super::*;

/// WAL checkpoint + VACUUM for
/// any estate stranded in the `reclaimPending` state — typically because a
/// previous `mootx01 upgrade` was interrupted before physical reclamation
/// completed. Idempotent: estates already at `complete` (or not yet migrated
/// to the shared-content migration) are silently skipped. Retryable on failure.
///
/// `mootx01 upgrade` is the ONLY migration vehicle: no
/// detection or prompting lives anywhere else. Unattended and
/// non-interactive — a correctness migration must also converge
/// scripted/service upgrades.
///
/// Opens through `EstateCoordinator` rather than `SqliteStorage` alone
/// because `complete_shared_content_reclaim` uses the coordinator's
/// migration-host seam. Encryption is handled automatically:
/// `SqliteDrawerStore::from_path` → `SqliteStorage::new` adopts the sibling
/// `db.key` on its own, so keyed and plaintext estates both open correctly.
///
/// Bring the trainable provider bases a populated estate carries
/// (random-indexing and LSA in every build)
/// onto the basis format this binary's codec writes. A basis row persisted
/// under an earlier format version holds vectors pooled the old way; the
/// corpus opens such a slot untrained and its open-time provider reconcile
/// retrains it from the estate's content and re-embeds every row. This step
/// runs that rebuild here, under the daemon quiesce, so it happens at upgrade
/// time and is reported, rather than on the next serve open.
///
/// Eligibility is a raw read of `corpus_provider_basis`: any part-0 row whose
/// frame version byte differs from `BASIS_FORMAT_VERSION`. An estate with no
/// such table (it never held a trained basis) or with every row current is
/// skipped. Idempotent: after one pass every row carries the current version
/// and the step is a no-op. Runs BEFORE the span-encode step so that
/// step's open does not absorb the rebuild unreported.
///
/// `mootx01 upgrade` is the ONLY migration vehicle.
/// Returns successful no-work or completion, otherwise the failure as a
/// `StepCause`: an owner's cause as returned, or a CLI refusal (the quiesce among them).
pub(super) fn run_dense_pooling_convergence(record: &EstateRecord, now_ms: i64) -> StepResult {
    use corpus_kit_providers::BASIS_FORMAT_VERSION;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }
    // Eligibility: a single read of the basis frames, before any quiesce.
    let stale = match stale_format_basis_providers(&estate) {
        Ok(stale) => stale,
        Err(e) => {
            println!(
                "  ✗ dense pooling convergence: could not read corpus_provider_basis: {e}\n    Run `mootx01 upgrade` to retry."
            );
            return Err(e);
        }
    };
    if stale.is_empty() {
        println!("  ✓ dense pooling: provider bases already at basis format v{BASIS_FORMAT_VERSION}");
        return Ok(());
    }
    // Single-writer discipline: the resident daemon is stopped around the
    // work only when this is its estate (the helper prints why when it is
    // not). `None` means the daemon would not stop: the work did not run, and
    // the step fails with the quiesce refusal.
    let Some(ok) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "dense pooling convergence",
        &PlatformDaemon,
        || {
            let result = (|| -> Result<Vec<String>, StepCause> {
                // Maintenance open: skips default-wing seeding so upgrade never
                // creates content. Opening wires the corpus, which runs the
                // provider reconcile: every slot whose persisted basis was
                // refused for format skew opens untrained, retrains from the
                // estate's content, and re-covers every row under the new basis
                // before the open returns. Dropping the registry stops and joins
                // the drain worker.
                let reg = maintenance_registry(&estate.display().to_string(), now_ms)?;
                drop(reg);
                stale_format_basis_providers(&estate)
            })();
            match result {
                Ok(remaining) if remaining.is_empty() => {
                    println!(
                        "  ✓ dense pooling convergence: {} retrained to basis format v{BASIS_FORMAT_VERSION}; dense vectors re-embedded",
                        stale.join(", ")
                    );
                    Ok(())
                }
                Ok(remaining) => {
                    println!(
                        "  ✗ dense pooling convergence: {} still at an earlier basis format after the rebuild.\n    Run `mootx01 upgrade` to retry.",
                        remaining.join(", ")
                    );
                    Err(StepCause::refused(format!("provider bases still at an earlier format: {}", remaining.join(", "))))
                }
                Err(e) => {
                    println!(
                        "  ✗ dense pooling convergence failed: {e}\n    Recall keeps serving through the lexical and stateless lanes; the stale dense slots stay untrained until the rebuild completes. Run `mootx01 upgrade` to retry."
                    );
                    Err(e)
                }
            }
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}
