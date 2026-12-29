use super::*;
use crate::commands::read_answer_line::read_answer_line;
use persistence_kit::estate_migration as migration;
use std::io::IsTerminal;
use std::path::Path;

pub(super) fn offer_estate_encryption_if_needed(record: &EstateRecord, now_millis: i64) {
    let estate = record.database_path();

    if record.kind != EstateRecordKind::Registered {
        println!(
            "  estate '{}' is transient; only a registered estate can be encrypted",
            record.name
        );
        return;
    }
    if !encryption_offer_applies(record, migration::detect_estate_file_state(&estate)) {
        return;
    }
    if !io::stdin().is_terminal() {
        return;
    }

    println!(
        "\nYour memory estate at {}\n\
         is not encrypted at rest. mootx01 can encrypt it now: the estate is\n\
         cloned into an encrypted copy, verified row-for-row, and swapped in\n\
         at the same path. Your original is kept beside it until you delete it.",
        estate.display()
    );
    print!("Encrypt the estate now? Type 'yes' to confirm: ");
    let _ = io::stdout().flush();
    if read_answer_line(&mut io::stdin().lock()).trim() != "yes" {
        println!("Leaving the estate as it is. Run `mootx01 upgrade` again any time to encrypt it.");
        return;
    }

    let mut cleared = false;
    let outcome = encrypt_migration_in_order(
        || {
            cleared = clear_plaintext_declaration_before_key(record).map_err(|e| e.to_string())?;
            Ok(())
        },
        || {
            let declared = manifest_refresh::declared_encryption(record).map_err(|e| e.to_string())?;
            let backup = persistence_kit::InstallKeyBackup::platform_default().map_err(|e| e.to_string())?;
            crate::commands::db::provide_install_key(&estate, declared, &backup)
                .map(|provided| provided.key).map_err(|e| e.to_string())
        },
        |key| migrate_with_daemon(record, &estate, &key),
        || record_encrypted_after_migration(record, now_millis, write_encrypted_manifest),
    );
    report_outcome(outcome, cleared);
}

fn migrate_with_daemon(
    record: &EstateRecord, estate: &Path, key: &[u8],
) -> Result<(migration::LegacySwap, Option<bool>), String> {
    let finding = ResidentFinding::read(&record.pid_path());
    let resident = finding.serves_estate();
    if !resident {
        println!("{}", ResidentFinding::not_serving_line(Some(&finding), false));
    }
    let daemon: &dyn DaemonControl = if resident { &PlatformDaemon } else { &NoDaemon };
    let was_running = daemon.is_running();
    if was_running && !daemon.stop() {
        return Err("The resident daemon would not stop; the estate file is untouched.\n\
                    Stop it manually and run `mootx01 upgrade` again.".into());
    }

    println!("Encrypting the estate\u{2026}");
    let copy = estate.with_file_name(format!(
        "{}.encrypting",
        estate.file_name().unwrap_or_default().to_string_lossy()
    ));
    migration::remove_database(&copy);
    let outcome = migration::export_encrypted_copy(estate, &copy, key)
        .and_then(|()| migration::verify_encrypted_copy(estate, &copy, key))
        .and_then(|counts| {
            migration::swap_in_encrypted_copy(estate, &copy).map(|swap| (counts, swap))
        });
    let restarted = was_running.then(|| daemon.start());
    let (counts, swap) = outcome.map_err(|e| format!(
        "Migration failed: {e}\n\
         Your estate is still the plaintext original at {}.\n\
         The encryption key (db.key) beside the estate is kept. The estate opens as\n\
         plaintext with encryption pending; the next `mootx01 upgrade` loads the same key.",
        estate.display()
    ))?;
    println!("  ✓ Estate encrypted in place at {}", estate.display());
    println!("  ✓ Verified: {counts}");
    Ok((swap, restarted))
}

fn report_outcome(outcome: EncryptMigrationOutcome<(migration::LegacySwap, Option<bool>)>, cleared: bool) {
    use EncryptMigrationOutcome::*;

    let (swap, restarted) = match outcome {
        ClearFailed(e) => {
            println!(
                "The plaintext declaration in {} could not be cleared ({e}).\n\
                 Nothing was changed; the estate is untouched.",
                genius_locus_kit::EstateCatalogNames::MANIFEST
            );
            return;
        }
        KeyFailed(e) => {
            println!("Could not provision an encryption key ({e}).");
            if cleared {
                println!("The plaintext declaration was cleared; the estate file is untouched. Run `mootx01 upgrade` again to provide the key.");
            } else {
                println!("The estate file is untouched.");
            }
            return;
        }
        MigrateFailed(e) => {
            println!("{e}");
            return;
        }
        Recorded(result) => result,
        RecordFailed(result, e) => {
            println!(
                "  \u{2717} The estate is encrypted, but {} was not updated: {e}\n    Run `mootx01 upgrade` to retry.",
                genius_locus_kit::EstateCatalogNames::MANIFEST
            );
            result
        }
    };
    match restarted {
        Some(false) => println!(
            "  ✗ The daemon did not restart cleanly. Restart it manually,\n\
               or run: mootx01 serve --http auto"
        ),
        Some(true) => println!("  ✓ Daemon restarted over the encrypted estate."),
        None => {}
    }
    println!(
        "  ✓ Your original estate was kept at:\n    {}\n    \
         That copy is STILL UNENCRYPTED \u{2014} deleting it is the final\n    \
         step of this migration, not optional cleanup.",
        swap.retained_original.display()
    );
    for line in still_unencrypted_sibling_lines(&swap.siblings) {
        println!("{line}");
    }
}
