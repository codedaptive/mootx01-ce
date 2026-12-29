use super::*;

pub(super) fn run_ssc_facts_backfill(record: &EstateRecord, now_ms: i64) -> StepResult {
    use super::super::converge_debt_ledger::ConvergeDebtLedger;
    use super::super::ssc_facts_estate_payments::EstatePayments;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }
    let Some(ok) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "ssc facts backfill",
        &PlatformDaemon,
        || {
            let result = (|| -> Result<(), StepCause> {
                // Maintenance open: runs the migration chain and wires the
                // corpus without seeding content (upgrade never creates content).
                let reg = maintenance_registry(&estate.display().to_string(), now_ms)?;
                // The poisoned guard borrows the registry, so it cannot escape as an owned
                // cause. The poison is std's, not an owner's: its Display is kept in a CLI
                // refusal's text.
                let mut guard = reg.coord.lock()
                    .map_err(|poison| StepCause::refused(format!("estate coordinator lock poisoned: {poison}")))?;
                let mut payments = EstatePayments { coord: &mut guard, handle: reg.default.handle, now_ms };
                super::super::ssc_facts_convergence::run(&ConvergeDebtLedger::new(&record.directory), &mut payments,
                                                  std::sync::Arc::new(|line: &str| println!("{line}")))
                    .map(|_| ())
                    .map_err(StepCause::owner_display)
            })();
            if let Err(e) = &result {
                println!("  ✗ ssc facts backfill failed: {e}\n    Rows already written keep their facts. Run `mootx01 upgrade` to retry.");
            }
            result
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}
