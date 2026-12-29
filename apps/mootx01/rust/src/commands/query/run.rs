//! commands/query/run.rs — `mootx01 query`: resolve `--db`, build the
//! initialize + tools/call frames, pick the transport, and render the reply.

use std::process::ExitCode;

use super::parse_kv_args::parse_kv_args;
use super::subprocess_call::subprocess_call;
use super::tools_call_frame::tools_call_frame;
use crate::core::build_frame::build_frame;
use crate::core::daemon_client;
use crate::exit;

pub fn run(verb: String, db: Option<String>, json: bool, args: Vec<String>) -> ExitCode {
    // `--db` is resolved by the catalog here, so a bad value fails in this
    // process with the catalog's message instead of inside the serve child.
    // The value itself is passed to serve unchanged; serve resolves it the
    // same way (a registered name, or `<dir>/<name>` for a transient estate).
    if let Err(e) = crate::core::estate_open::catalog(db.as_deref()) {
        eprintln!("mootx01 query: {e}");
        return ExitCode::from(exit::FAILURE);
    }

    let arguments = match parse_kv_args(&args) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(exit::FAILURE);
        }
    };

    let init = build_frame(1, "initialize", &serde_json::json!({
        "protocolVersion": "2024-11-05",
        "capabilities": {},
        "clientInfo": {"name": "mootx01-query", "version": crate::CURRENT_VERSION}
    }));
    let call = tools_call_frame(&verb, &arguments);

    let response = if db.is_none() && daemon_client::alive(daemon_client::resolved_port()) {
        let port = daemon_client::resolved_port();
        match daemon_client::post_frame(port, call.as_bytes()) {
            Ok((200, body)) => match serde_json::from_slice(&body) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("mootx01 query: daemon returned non-JSON: {e}");
                    return ExitCode::from(exit::FAILURE);
                }
            },
            Ok((status, _)) => {
                eprintln!("mootx01 query: daemon returned HTTP {status}");
                return ExitCode::from(exit::FAILURE);
            }
            Err(e) => {
                eprintln!("mootx01 query: daemon request failed: {e}");
                return ExitCode::from(exit::FAILURE);
            }
        }
    } else {
        match subprocess_call(db.as_deref(), &init, &call) {
            Ok(v) => v,
            Err(msg) => {
                eprintln!("{msg}");
                return ExitCode::from(exit::FAILURE);
            }
        }
    };

    render(&response, json)
}

/// Print the response. `--json` → the raw frame pretty-printed. Default →
/// the result.content[].text blocks joined; JSON-RPC errors go to stderr
/// with exit 1.
fn render(response: &serde_json::Value, json: bool) -> ExitCode {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(response).unwrap_or_else(|_| response.to_string())
        );
        return ExitCode::from(if response.get("error").is_some() {
            exit::FAILURE
        } else {
            exit::OK
        });
    }
    if let Some(err) = response.get("error") {
        let msg = err.get("message").and_then(|m| m.as_str()).unwrap_or("error");
        eprintln!("mootx01 query: {msg}");
        return ExitCode::from(exit::FAILURE);
    }
    let texts: Vec<&str> = response
        .pointer("/result/content")
        .and_then(|c| c.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|i| i.get("text").and_then(|t| t.as_str()))
                .collect()
        })
        .unwrap_or_default();
    if texts.is_empty() {
        // No text content: fall back to the raw result.
        if let Some(result) = response.get("result") {
            println!(
                "{}",
                serde_json::to_string_pretty(result).unwrap_or_else(|_| result.to_string())
            );
        }
    } else {
        for t in texts {
            println!("{t}");
        }
    }
    ExitCode::from(exit::OK)
}
