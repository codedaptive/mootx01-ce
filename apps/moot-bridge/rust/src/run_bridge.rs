use crate::bridge::{BridgeServer, PARSE_ERROR_CODE};
use crate::config::BridgeConfig;
use crate::{read_bounded_line, start_backend, BoundedLine, BridgeError, CLIENT_FRAME_MAX_BYTES};
use std::io::{BufRead, Write};

/// Runs the bridge against the given reader (client requests) and writer (client
/// responses). Starts and handshakes both backends, drives the loop until the
/// reader hits EOF, then writes the final stats block to `diagnostics` (stderr).
///
/// Split out from `main` so tests can drive it with in-memory pipes and a
/// scripted client.
pub fn run_bridge<R: BufRead, W: Write, D: Write>(
    config: &BridgeConfig,
    mut client_in: R,
    mut client_out: W,
    mut diagnostics: D,
) -> Result<(), BridgeError> {
    let mut backend_a = start_backend(&config.backend_a.name, &config.backend_a.command,
                                      config.backend_a.verb_map.clone())?;
    let backend_b = match start_backend(&config.backend_b.name, &config.backend_b.command,
                                        config.backend_b.verb_map.clone()) {
        Ok(backend) => backend,
        Err(e) => {
            // Backend A is already running. Stop it before returning B's error. Dropping
            // A would also stop it, since `stop` is idempotent; the explicit call makes
            // the teardown visible at the point of failure.
            backend_a.transport.stop();
            return Err(e);
        }
    };
    let primary_index = if config.primary == config.backend_a.name { 0 } else { 1 };
    let mut server = BridgeServer::new(vec![backend_a, backend_b], primary_index);

    let _ = writeln!(
        diagnostics,
        "[bridge] ready: backends [{}, {}], primary={}",
        config.backend_a.name, config.backend_b.name, config.primary
    );

    let mut deliver = |response: &str| {
        client_out
            .write_all(response.as_bytes())
            .and_then(|_| client_out.write_all(b"\n"))
            .and_then(|_| client_out.flush())
            .map_err(|e| BridgeError(format!("write client: {e}")))
    };
    loop {
        let frame = read_bounded_line(&mut client_in, CLIENT_FRAME_MAX_BYTES)
            .map_err(|e| BridgeError(format!("read client: {e}")))?;
        let result = match frame {
            BoundedLine::Eof => break,
            // A drained EOF tail is refused too; the following read ends the session.
            BoundedLine::OverCap { .. } => deliver(&BridgeServer::protocol_error_line(
                PARSE_ERROR_CODE,
                "client frame exceeds 4 MiB",
            )),
            // Invalid UTF-8 is a parse refusal, not a client-channel failure.
            BoundedLine::NotUtf8 => deliver(&BridgeServer::protocol_error_line(
                PARSE_ERROR_CODE,
                "Parse error: client frame is not valid JSON",
            )),
            BoundedLine::Line(line) => {
                let trimmed = line.trim_end_matches(['\r', '\n']);
                if trimmed.is_empty() {
                    continue;
                }
                server.handle_message_then(trimmed, &mut deliver)
            }
        };
        // Refused notification sends have no client reply; drain their diagnostics
        // one line each before reading the next client message.
        for note in server.take_diagnostics() {
            let _ = writeln!(diagnostics, "{note}");
        }
        result?;
    }

    let (snapshot, mut backends) = server.into_parts();
    let _ = write!(diagnostics, "{}", snapshot.rendered("[bridge] final stats"));
    for b in backends.iter_mut() {
        b.transport.stop();
    }
    Ok(())
}
