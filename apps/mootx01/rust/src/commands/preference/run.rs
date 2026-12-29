//! commands/preference/run.rs — one `preference` subcommand, start to exit code.

use std::process::ExitCode;

use super::apply::apply;
use super::operation::Operation;
use super::validate::validate;
use super::{estate_path, open_estate};
use crate::cli::PreferenceCommand;
use crate::exit;

pub fn run(cmd: PreferenceCommand) -> ExitCode {
    let (db, operation) = match cmd {
        PreferenceCommand::List { db } => (db, Operation::List),
        PreferenceCommand::Get { key, db } => (db, Operation::Get { key }),
        PreferenceCommand::Set { key, value, db } => (db, Operation::Set { key, value }),
    };
    if matches!(&operation, Operation::Get {key} | Operation::Set {key,..} if key==model_runtime_kit::RUNTIME_MEMORY_PREFERENCE_KEY) {
        let result=(||->Result<String,String> {
            if db.is_some() {return Err("runtime memory budget is device-wide; omit --db".into());}
            let directory=genius_locus_kit::EstateCatalog::configuration_directory();
            if let Operation::Set {value,..}=&operation {
                let bytes=value.parse::<i64>().map_err(|_|"memory budget must be a positive byte count")?;
                model_runtime_kit::write_memory_preference(&directory,bytes).map_err(|e|format!("{e:?}"))?;
            }
            let value=model_runtime_kit::read_memory_preference(&directory).map_err(|e|format!("{e:?}"))?.map(|n|n.to_string()).unwrap_or_else(||"default".into());
            Ok(if matches!(&operation,Operation::Set {..}) {format!("runtime_memory_budget_bytes {value}\n")}else{format!("{value}\n")})
        })();
        return match result {Ok(output)=>{print!("{output}");ExitCode::from(exit::OK)},Err(error)=>{eprintln!("{error}");ExitCode::from(exit::FAILURE)}};
    }
    let result = validate(&operation).and_then(|()| estate_path("preference", db.as_deref())).and_then(|provisioned| {
        if let Some(creation) = provisioned.created_unencrypted {
            eprintln!("{}", creation.notice("preference", &provisioned.name, &provisioned.directory));
        }
        let estate = open_estate(&provisioned.path)?;
        apply(&operation, &estate.coordinator, &estate.handle)
    });
    match result {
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
