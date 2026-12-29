//! commands/facts.rs — `mootx01 facts floor [VALUE]`: the estate-wide fact
//! confidence floor (contract 2.0.0 C17).
//!
//!   facts floor [--db <value>]            print the floor
//!   facts floor <VALUE> [--db <value>]    set it (a number in [0, 1]), print the read-back
//!
//! An extracted fact whose confidence is below the floor is not stored and is
//! never shown for review. The floor applies when facts are stored, so raising
//! it never deletes a stored fact. An estate that has never set one reads 0.
//! The extraction duty reads the floor at the start of each batch, so no
//! daemon restart is needed. The estate is resolved and opened as `preference`
//! does.

use std::process::ExitCode;

use genius_locus_kit::fact_confidence_floor_text;

use crate::cli::FactsCommand;
use crate::commands::preference::{estate_path, open_estate};
use crate::exit;

/// Run one `facts` subcommand. Exit 0 with the output on stdout, or 1 with
/// the reason on stderr.
pub fn run(cmd: FactsCommand) -> ExitCode {
    let FactsCommand::Floor { value, db } = cmd;
    match floor(value.as_deref(), db.as_deref()) {
        Ok(output) => {
            print!("{output}");
            ExitCode::from(exit::OK)
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(exit::FAILURE)
        }
    }
}

/// The new floor `text` names, refused unless it is a finite number in [0, 1].
fn parse_floor(text: &str) -> Result<f64, String> {
    text.parse::<f64>()
        .ok()
        .and_then(|value| fact_extraction_kit::validated_confidence_floor(value).ok())
        .ok_or_else(|| format!("invalid floor '{text}'; the fact confidence floor is a number in [0, 1]"))
}

fn floor(value: Option<&str>, db: Option<&str>) -> Result<String, String> {
    let requested = value.map(parse_floor).transpose()?;
    let provisioned = estate_path("facts", db)?;
    if let Some(creation) = provisioned.created_unencrypted {
        eprintln!("{}", creation.notice("facts", &provisioned.name, &provisioned.directory));
    }
    let estate = open_estate(&provisioned.path)?;
    if let Some(floor) = requested {
        // The command's wall clock stamps the row (entry point; engines take `now`).
        let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis().min(i64::MAX as u128) as i64).unwrap_or(0);
        estate.coordinator.provision_fact_confidence_floor(&estate.handle, floor, now_ms)
            .map_err(|e| format!("could not set the fact confidence floor: {e}"))?;
    }
    // The read-back is what the estate now holds, not what was asked for.
    let stored = estate.coordinator.provisioned_fact_confidence_floor(&estate.handle)
        .map_err(|e| format!("could not read the fact confidence floor: {e}"))?;
    Ok(match requested {
        Some(_) => format!("fact_confidence_floor {}\n", fact_confidence_floor_text(stored)),
        None => format!("{}\n", fact_confidence_floor_text(stored)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::test_support::{ConfigurationOverrideReset, ScratchDir};

    #[test]
    fn floor_defaults_to_zero_is_set_read_back_and_refused_outside_the_unit_interval() {
        // Estate resolution reads the process-wide catalog configuration
        // directory, which other tests in this executable point at their own
        // scratch directories and delete. Hold the shared lock and point it at
        // this test's scratch directory, as the db and preference tests do.
        let _guard = crate::core::estate_adoption::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let root = ScratchDir::new("facts-command");
        std::fs::create_dir_all(root.join("config")).unwrap();
        genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(root.join("config")));
        let _reset = ConfigurationOverrideReset;
        let db = root.join("scratch").display().to_string();
        assert_eq!(floor(None, Some(&db)).unwrap(), "0.0\n");
        assert_eq!(floor(Some("0.35"), Some(&db)).unwrap(), "fact_confidence_floor 0.35\n");
        assert_eq!(floor(None, Some(&db)).unwrap(), "0.35\n");
        assert_eq!(floor(Some("1"), Some(&db)).unwrap(), "fact_confidence_floor 1.0\n");
        for bad in ["1.5", "-0.1", "nan", "high"] {
            let refused = floor(Some(bad), Some(&db)).unwrap_err();
            assert!(refused.contains(&format!("invalid floor '{bad}'")), "{refused}");
        }
        assert_eq!(floor(None, Some(&db)).unwrap(), "1.0\n");
    }

    #[test]
    fn the_parser_takes_one_value_including_a_negative_number() {
        use crate::cli::{parse, Command};
        let args = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(parse(&args(&["facts", "floor"])).unwrap(),
            Command::Facts(FactsCommand::Floor { value: None, db: None }));
        assert_eq!(parse(&args(&["facts", "floor", "-0.1", "--db", "x"])).unwrap(),
            Command::Facts(FactsCommand::Floor { value: Some("-0.1".into()), db: Some("x".into()) }));
        assert!(parse(&args(&["facts", "floor", "0.1", "0.2"])).is_err());
        assert!(parse(&args(&["facts"])).is_err());
    }
}
