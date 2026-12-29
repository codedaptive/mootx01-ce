use std::process::ExitCode;

use serde_json::Value;

use crate::cli::BotLinkSub;

use super::{call_engine, list_engine, overlay_arguments, parse_args_json, parse_kv_arguments, ping_engine, read_stdin_frame,
    resolve_transport, rpc_engine, serialize_stdout, Outcome};

/// Entry point: resolve transport, run the subcommand engine, emit stdout,
/// return exit code.
pub fn run(sub: BotLinkSub, http: Option<String>, db: Option<String>) -> ExitCode {
    // --args validation for call is done BEFORE transport resolution:
    // a bad --args JSON exits 64 without constructing any transport or
    // network connection.
    let (_call_verb, call_args) = if let BotLinkSub::Call { ref verb, ref args_json, ref kv } = sub {
        let base = if let Some(json_str) = args_json {
            match parse_args_json(json_str) {
                Some(v) => v,
                None => {
                    let outcome = Outcome::usage_error("--args must be a JSON object");
                    return emit(outcome);
                }
            }
        } else {
            Value::Object(serde_json::Map::new())
        };
        let overlay = parse_kv_arguments(kv);
        let merged = overlay_arguments(base, overlay);
        (Some(verb.clone()), Some(merged))
    } else {
        (None, None)
    };

    let mut transport = match resolve_transport(http.as_deref(), db.as_deref()) {
        Ok(t) => t,
        Err(outcome) => return emit(outcome),
    };

    let outcome = match &sub {
        BotLinkSub::Ping => ping_engine(&mut transport),
        BotLinkSub::List => list_engine(&mut transport),
        BotLinkSub::Call { verb, .. } => {
            call_engine(verb, call_args.unwrap_or(Value::Object(serde_json::Map::new())), &mut transport)
        }
        BotLinkSub::Rpc { frame } => {
            let raw = match frame {
                Some(s) => s.clone(),
                None => match read_stdin_frame() {
                    Ok(s) => s,
                    Err(outcome) => return emit(outcome),
                },
            };
            rpc_engine(&raw, &mut transport)
        }
    };

    emit(outcome)
}

fn emit(outcome: Outcome) -> ExitCode {
    if let Some(v) = outcome.stdout {
        println!("{}", serialize_stdout(&v));
    }
    ExitCode::from(outcome.code)
}
