//! `parse_serve`: the `mootx01 serve` flags.

use super::{read_long_option, unexpected, Args, Command, HttpMode, UsageError};

pub(super) fn parse_serve(it: &mut Args) -> Result<Command, UsageError> {
    let (mut db, mut http, mut frozen, mut in_memory) = (None, None, false, false);
    let mut mount = Vec::new();
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(
            a, it, "serve", &["--db", "--mount", "--http"], &["--frozen", "--in-memory"],
        )?;
        match a {
            "--db" => db = value,
            "--frozen" => frozen = true,
            "--in-memory" => in_memory = true,
            "--mount" => mount.push(value.unwrap()),
            "--http" => {
                let v = value.unwrap();
                http = Some(if v == "auto" {
                    HttpMode::Auto
                } else {
                    HttpMode::Port(v.parse::<u16>().map_err(|_| {
                        UsageError(format!(
                            "Error: '--http' expects a port number or 'auto', got '{v}'."
                        ))
                    })?)
                });
            }
            "--help" | "-h" => return Ok(Command::HelpFor("serve")),
            other => return Err(unexpected(other, "serve")),
        }
    }
    Ok(Command::Serve { db, http, frozen, in_memory, mount })
}

#[cfg(test)]
#[path = "parse_serve_tests.rs"]
mod tests;
